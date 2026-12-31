#!/usr/bin/env bash
set -euo pipefail

# Build Raspberry Pi 4 A/B tryboot SD image for Open Universal Radio.
VARIANT="${OUR_VARIANT:-full}"
OUTPUT_IMG="dist/our-pi4-${VARIANT}-ab.img"
DRY_RUN="${DRY_RUN:-0}"

for arg in "$@"; do
  if [[ "${arg}" == "--dry-run" ]]; then
    DRY_RUN=1
  elif [[ -n "${arg}" && "${arg}" != -* ]]; then
    OUTPUT_IMG="${arg}"
  fi
done

WORK_DIR="$(mktemp -d)"
trap 'rm -rf "${WORK_DIR}"' EXIT

cat > "${WORK_DIR}/autoboot.txt" <<'EOF'
[all]
tryboot_a_b=1
boot_partition=2

[tryboot]
boot_partition=3
EOF

cat > "${WORK_DIR}/our-healthcheck.sh" <<'EOF'
#!/usr/bin/env bash
set -euo pipefail
# Confirm healthy daemon self-test before committing A/B tryboot slot.
if /usr/local/bin/our-daemon --self-test; then
  if [[ -f /boot/firmware/tryboot_pending ]]; then
    mv /boot/firmware/autoboot.txt.next /boot/firmware/autoboot.txt
    rm -f /boot/firmware/tryboot_pending
  fi
  exit 0
fi
echo "OUR self-test failed; rebooting to fallback partition" >&2
systemctl reboot || reboot
EOF
chmod +x "${WORK_DIR}/our-healthcheck.sh"

echo "[pi_ab_image] variant=${VARIANT} output=${OUTPUT_IMG} dry_run=${DRY_RUN}"
echo "[pi_ab_image] layout: p1=autoboot(64M) p2=boot_a(256M) p3=boot_b(256M) p4=rootfs_a(2G) p5=rootfs_b(2G) p6=userdata(rest)"

if [[ "${DRY_RUN}" == "1" ]]; then
  echo "[pi_ab_image] dry-run complete; generated autoboot.txt and our-healthcheck.sh templates"
  exit 0
fi

mkdir -p "$(dirname "${OUTPUT_IMG}")"
truncate -s 5G "${OUTPUT_IMG}"
sfdisk "${OUTPUT_IMG}" <<'EOF'
label: gpt
size=64M, type=C12A7328-F81F-11D2-BA4B-00A0C93EC93B, name="autoboot"
size=256M, type=C12A7328-F81F-11D2-BA4B-00A0C93EC93B, name="boot_a"
size=256M, type=C12A7328-F81F-11D2-BA4B-00A0C93EC93B, name="boot_b"
size=2048M, type=0FC63DAF-8483-4772-8E79-3D69D8477DE4, name="rootfs_a"
size=2048M, type=0FC63DAF-8483-4772-8E79-3D69D8477DE4, name="rootfs_b"
type=0FC63DAF-8483-4772-8E79-3D69D8477DE4, name="userdata"
EOF
echo "[pi_ab_image] partitioned image created at ${OUTPUT_IMG}"

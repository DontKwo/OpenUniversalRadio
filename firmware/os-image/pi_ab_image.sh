#!/usr/bin/env bash
set -euo pipefail

# Build Raspberry Pi 4 A/B tryboot SD image for Open Universal Radio.
VARIANT="${OUR_VARIANT:-full}"
OUTPUT_IMG="${1:-dist/our-pi4-${VARIANT}-ab.img}"
DRY_RUN="${DRY_RUN:-0}"

if [[ "${1:-}" == "--dry-run" ]]; then
  DRY_RUN=1
  OUTPUT_IMG="${2:-dist/our-pi4-${VARIANT}-ab.img}"
fi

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
reboot 0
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
label: dos
size=64M, type=c
size=256M, type=c
size=256M, type=c
size=2048M, type=83
size=2048M, type=83
type=83
EOF
echo "[pi_ab_image] partitioned image created at ${OUTPUT_IMG}"

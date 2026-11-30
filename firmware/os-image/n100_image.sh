#!/usr/bin/env bash
set -euo pipefail

# Build x86_64 N100 mini-PC A/B EFI image for Open Universal Radio.
VARIANT="${OUR_VARIANT:-full}"
OUTPUT_IMG="dist/our-n100-${VARIANT}-ab.img"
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

cat > "${WORK_DIR}/99-our-radios.rules" <<'EOF'
# RTL-SDR Blog V4, ADALM-Pluto, HackRF Pro, and RP2040 Safety Controller
SUBSYSTEM=="usb", ATTR{idVendor}=="0bda", ATTR{idProduct}=="2838", MODE="0660", GROUP="plugdev"
SUBSYSTEM=="usb", ATTR{idVendor}=="0456", ATTR{idProduct}=="b673", MODE="0660", GROUP="plugdev"
SUBSYSTEM=="usb", ATTR{idVendor}=="1d50", ATTR{idProduct}=="6089", MODE="0660", GROUP="plugdev"
SUBSYSTEM=="tty", ATTRS{idVendor}=="2e8a", ATTRS{idProduct}=="000a", MODE="0660", GROUP="dialout", SYMLINK+="our_safety_ctrl"
EOF

cat > "${WORK_DIR}/our-slot-a.conf" <<'EOF'
title   Open Universal Radio (Slot A)
linux   /vmlinuz-our-a
initrd  /initrd-our-a.img
options root=PARTLABEL=OUR_SYS_A ro quiet systemd.boot_success=0
EOF

echo "[n100_image] variant=${VARIANT} output=${OUTPUT_IMG} dry_run=${DRY_RUN}"
echo "[n100_image] GPT layout: p1=ESP(512M) p2=OUR_SYS_A(4G) p3=OUR_SYS_B(4G) p4=OUR_DATA(rest)"

if [[ "${DRY_RUN}" == "1" ]]; then
  echo "[n100_image] dry-run complete; generated systemd-boot A/B entry and SDR udev rules"
  exit 0
fi

mkdir -p "$(dirname "${OUTPUT_IMG}")"
truncate -s 10G "${OUTPUT_IMG}"
sfdisk "${OUTPUT_IMG}" <<'EOF'
label: gpt
size=512M, type=U, name="ESP"
size=4096M, type=L, name="OUR_SYS_A"
size=4096M, type=L, name="OUR_SYS_B"
type=L, name="OUR_DATA"
EOF
echo "[n100_image] GPT image created at ${OUTPUT_IMG}"

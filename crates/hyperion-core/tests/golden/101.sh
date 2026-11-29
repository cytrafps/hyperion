/usr/bin/qemu-system-x86_64 \
  -nodefaults \
  -no-user-config \
  -name ubuntu-docker,debug-threads=on \
  -machine q35,accel=kvm,kernel-irqchip=on \
  -cpu host \
  -smp 8,sockets=1,cores=4,threads=2 \
  -m 8G \
  -drive if=pflash,unit=0,format=raw,readonly=on,file=/usr/share/OVMF/OVMF_CODE_4M.fd \
  -drive if=pflash,unit=1,format=raw,file=/dev/zvol/tank/vm-101-efi \
  -object iothread,id=io-scsi0 \
  -device virtio-scsi-pci,id=ctl-scsi0,iothread=io-scsi0 \
  -drive file=/dev/zvol/tank/vm-101-disk-0,if=none,id=drive-scsi0,format=raw,cache=none,aio=io_uring,discard=unmap \
  -device scsi-hd,drive=drive-scsi0,bus=ctl-scsi0.0,bootindex=1,rotation_rate=1 \
  -netdev tap,id=net0,ifname=tap101i0,script=no,downscript=no,vhost=on,queues=4 \
  -device virtio-net-pci,netdev=net0,mac=52:54:00:1C:CE:B1,bootindex=2,mq=on,vectors=10 \
  -chardev socket,id=qga0,path=/run/hyperion/101/qga.sock,server=on,wait=off \
  -device virtio-serial-pci,id=vserial0 \
  -device virtserialport,chardev=qga0,name=org.qemu.guest_agent.0 \
  -display none \
  -vga std \
  -vnc unix:/run/hyperion/101/vnc.sock \
  -chardev socket,id=ser0,path=/run/hyperion/101/serial0.sock,server=on,wait=off \
  -serial chardev:ser0 \
  -qmp unix:/run/hyperion/101/qmp.sock,server=on,wait=off

# Cœurs physiques 1-4 partagés : threads vCPU épinglés par hyperiond (cpuset), pas par QEMU
# net0 : port tap101i0 sur le pont vmbr0

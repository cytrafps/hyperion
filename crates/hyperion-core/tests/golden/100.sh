/usr/bin/qemu-system-x86_64 \
  -nodefaults \
  -no-user-config \
  -name win11-gaming,debug-threads=on \
  -machine q35,accel=kvm,kernel-irqchip=on,memory-backend=mem0 \
  -cpu host,+invtsc,hv_relaxed,hv_vapic,hv_spinlocks=0x1fff,hv_time,hv_synic,hv_stimer,hv_vpindex \
  -smp 8,sockets=1,cores=4,threads=2 \
  -m 16G \
  -object memory-backend-file,id=mem0,size=16G,mem-path=/dev/hugepages1G,prealloc=on \
  -drive if=pflash,unit=0,format=raw,readonly=on,file=/usr/share/OVMF/OVMF_CODE_4M.secboot.fd \
  -drive if=pflash,unit=1,format=raw,file=/dev/zvol/tank/vm-100-efi \
  -chardev socket,id=tpm0,path=/run/hyperion/100/swtpm.sock \
  -tpmdev emulator,id=tpm,chardev=tpm0 \
  -device tpm-crb,tpmdev=tpm \
  -object iothread,id=io-scsi0 \
  -device virtio-scsi-pci,id=ctl-scsi0,iothread=io-scsi0 \
  -drive file=/dev/zvol/tank/vm-100-disk-0,if=none,id=drive-scsi0,format=raw,cache=none,aio=io_uring,discard=unmap \
  -device scsi-hd,drive=drive-scsi0,bus=ctl-scsi0.0,bootindex=1,rotation_rate=1 \
  -object iothread,id=io-scsi1 \
  -device virtio-scsi-pci,id=ctl-scsi1,iothread=io-scsi1 \
  -drive file=/dev/zvol/tank/vm-100-disk-1,if=none,id=drive-scsi1,format=raw,cache=none,aio=io_uring,discard=unmap \
  -device scsi-hd,drive=drive-scsi1,bus=ctl-scsi1.0,bootindex=2,rotation_rate=1 \
  -netdev tap,id=net0,ifname=tap100i0,script=no,downscript=no,vhost=on,queues=8 \
  -device virtio-net-pci,netdev=net0,mac=BC:24:11:3A:9F:02,bootindex=3,mq=on,vectors=18 \
  -device vfio-pci,host=0000:03:00.0,multifunction=on,x-vga=on \
  -device vfio-pci,host=0000:03:00.1 \
  -device qemu-xhci,id=xhci \
  -device usb-host,bus=xhci.0,vendorid=0x046d,productid=0xc547 \
  -device usb-host,bus=xhci.0,hostbus=1,hostport=4 \
  -chardev socket,id=qga0,path=/run/hyperion/100/qga.sock,server=on,wait=off \
  -device virtio-serial-pci,id=vserial0 \
  -device virtserialport,chardev=qga0,name=org.qemu.guest_agent.0 \
  -display none \
  -vga none \
  -chardev socket,id=ser0,path=/run/hyperion/100/serial0.sock,server=on,wait=off \
  -serial chardev:ser0 \
  -qmp unix:/run/hyperion/100/qmp.sock,server=on,wait=off

# Cœurs physiques 8-11 réservés, retirés de l'ordonnanceur de l'hôte : threads vCPU épinglés par hyperiond (cpuset), pas par QEMU
# TPM : swtpm lancé par hyperiond sur /run/hyperion/100/swtpm.sock
# net0 : port tap100i0 sur le pont vmbr0, VLAN 20

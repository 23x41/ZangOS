#!/usr/bin/env python3
"""Boot the image in QEMU and check what it does.

Waits for the kernel to announce itself on the serial port, types a key through
QEMU's monitor, and checks that the kernel reports it. Also saves a screenshot
of the screen and the full serial log for the run.
"""

import os
import socket
import subprocess
import sys
import time

READY = "ZANGOS-READY"
EXPECTED_LINES = [
    "ZangOS 0.1",
    "booted from the BIOS into 64-bit long mode",
    "IDT: loaded, 48 vectors (32 exceptions, 16 interrupts)",
    "timer: 100 Hz, keyboard on interrupt",
    "DISK: sector 0 read, signature 55aa at 510",
    "FS: 2 files on the disk",
    "FS: hello.txt 18 bytes: hello from ZangOS",
    "waiting for a key on the PS/2 keyboard",
]


def wait_for(path: str, needle: str, timeout: float) -> bool:
    deadline = time.time() + timeout
    while time.time() < deadline:
        try:
            with open(path, "r", errors="replace") as handle:
                if needle in handle.read():
                    return True
        except FileNotFoundError:
            pass
        time.sleep(0.1)
    return False


def monitor(sock: socket.socket, command: str) -> None:
    sock.sendall((command + "\n").encode())
    time.sleep(0.3)


def main() -> int:
    if len(sys.argv) not in (2, 3):
        print("usage: boot-test.py <image> [artifacts dir]", file=sys.stderr)
        return 2
    image = os.path.abspath(sys.argv[1])
    artifacts = os.path.abspath(sys.argv[2] if len(sys.argv) == 3 else "artifacts")
    os.makedirs(artifacts, exist_ok=True)

    serial_path = os.path.join(artifacts, "serial.log")
    socket_path = os.path.join(artifacts, "monitor.sock")
    screen_path = os.path.join(artifacts, "screen.ppm")
    for path in (serial_path, socket_path, screen_path):
        if os.path.exists(path):
            os.remove(path)

    command = [
        "qemu-system-x86_64",
        "-m", "128M",
        "-drive", f"format=raw,file={image},if=ide",
        "-serial", f"file:{serial_path}",
        "-monitor", f"unix:{socket_path},server,nowait",
        "-display", "none",
        "-no-reboot",
    ]
    print("$ " + " ".join(command), flush=True)
    process = subprocess.Popen(command)

    ok = False
    failure = ""
    try:
        if not wait_for(serial_path, READY, 20):
            failure = f"the kernel never printed {READY}"
        else:
            with open(serial_path, "r", errors="replace") as handle:
                log = handle.read()
            missing = [line for line in EXPECTED_LINES if line not in log]
            if missing:
                failure = f"missing from the serial log: {missing}"
            elif not wait_for(serial_path, "TICKS: 200", 10):
                failure = "the timer never reached 200 ticks"
            else:
                deadline = time.time() + 10
                while not os.path.exists(socket_path) and time.time() < deadline:
                    time.sleep(0.1)
                with socket.socket(socket.AF_UNIX, socket.SOCK_STREAM) as sock:
                    sock.connect(socket_path)
                    sock.settimeout(5)
                    time.sleep(0.3)
                    monitor(sock, "sendkey z")
                    if not wait_for(serial_path, "KEY: z", 10):
                        failure = "the kernel did not report the key that was typed"
                    else:
                        monitor(sock, "sendkey f")
                        if not wait_for(serial_path, "FAULT: breakpoint (vector 3", 10):
                            failure = "the kernel did not report the fault the key asked for"
                        else:
                            monitor(sock, f"screendump {screen_path}")
                            ok = True
                    monitor(sock, "quit")
    finally:
        try:
            process.wait(timeout=10)
        except subprocess.TimeoutExpired:
            process.kill()
            process.wait()

    with open(serial_path, "r", errors="replace") as handle:
        log = handle.read()
    print("--- serial log ---")
    print(log.rstrip())
    print("--- end of serial log ---")

    if os.path.exists(screen_path):
        with open(screen_path, "rb") as handle:
            screen = handle.read()
        print(f"screenshot: {screen_path} ({len(screen)} bytes)")
    else:
        print("no screenshot was taken")

    if not ok:
        print(f"FAIL: {failure}")
        return 1
    print("PASS: the kernel booted, ticked, reported the key, and reported a fault")
    return 0


if __name__ == "__main__":
    sys.exit(main())

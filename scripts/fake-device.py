"""A device on a pseudo-terminal, for the scripts that open the real window: Linux and macOS.

Prints the path of its port, then sends three readings 20 times a second until it is stopped.

    python3 -I scripts/fake-device.py
"""

import math
import os
import pty
import time
import tty

device, port = pty.openpty()
tty.setraw(port)
os.set_blocking(device, False)
print(os.ttyname(port), flush=True)
sent = 0
while True:
    temperature = 21 + math.sin(sent / 8)
    humidity = 40 + 3 * math.cos(sent / 16)
    wind = 12 + 4 * math.sin(sent / 40)
    try:
        os.write(
            device,
            f"temp={temperature:.2f} hum={humidity:.2f} wind={wind:.2f}\r\n".encode(),
        )
        os.read(device, 4096)
    except BlockingIOError:
        pass  # nobody reads the port yet, or nothing was sent to the device
    sent += 1
    time.sleep(0.05)

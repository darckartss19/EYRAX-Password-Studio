"""Exercise the real diagnostic executable through binary stdin/stdout, no browser."""
import argparse
import json
from pathlib import Path
import struct
import subprocess

parser = argparse.ArgumentParser()
parser.add_argument('executable', type=Path)
parser.add_argument('--extension-id', required=True)
args = parser.parse_args()
origin = f'chrome-extension://{args.extension_id}/'

def frame(payload):
    return struct.pack('=I', len(payload)) + payload

def run(data, caller=origin):
    result = subprocess.run([str(args.executable.resolve()), caller], input=data,
                            capture_output=True, timeout=5)
    assert result.stderr == b''
    return result

request = frame(b'{"action":"status","version":1}')
reply = {'version': 1, 'state': 'diagnostic_only', 'vault_connected': False}

def decode(data):
    replies = []
    while data:
        assert len(data) >= 4
        size = struct.unpack('=I', data[:4])[0]
        assert 0 < size <= 16384 and len(data) >= size + 4
        replies.append(json.loads(data[4:4+size]))
        data = data[4+size:]
    return replies

result = run(request * 2)
assert result.returncode == 0 and decode(result.stdout) == [reply, reply]
result = run(request * 65)
assert result.returncode == 0 and decode(result.stdout) == [reply] * 64
for malformed in [b'\x01', struct.pack('=I', 0), struct.pack('=I', 16385),
                  struct.pack('=I', 10) + b'{}', frame(b'\xff'),
                  frame(b'{"action":"reveal","version":1}'),
                  frame(b'{"action":"status","version":1,"path":"x"}')]:
    result = run(malformed)
    assert result.returncode == 1 and result.stdout == b''
for caller in [origin + 'x', 'https://example.invalid/', 'chrome-extension://' + 'b'*32 + '/']:
    result = run(request, caller)
    assert result.returncode == 1 and result.stdout == b''
print('PASS: real host process, two responses, 64-message limit, malformed frames/JSON and caller rejection')

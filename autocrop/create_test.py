import struct, zlib, os, zipfile

def create_png(filename, width, height, r, g, b, border_size=20):
    def chunk(chunk_type, data):
        c = chunk_type + data
        return struct.pack('>I', len(data)) + c + struct.pack('>I', zlib.crc32(c) & 0xffffffff)
    
    raw = b''
    for y in range(height):
        raw += b'\x00'
        for x in range(width):
            if x < border_size or x >= width - border_size or y < border_size or y >= height - border_size:
                raw += struct.pack('BBBB', r, g, b, 255)
            else:
                raw += struct.pack('BBBB', 255 - r, 255 - g, 255 - b, 255)
    
    compressed = zlib.compress(raw)
    
    with open(filename, 'wb') as f:
        f.write(b'\x89PNG\r\n\x1a\n')
        # color type 6 = RGBA
        ihdr = struct.pack('>IIBBBBB', width, height, 8, 6, 0, 0, 0)
        f.write(chunk(b'IHDR', ihdr))
        f.write(chunk(b'IDAT', compressed))
        f.write(chunk(b'IEND', b''))

os.makedirs('test_images', exist_ok=True)
create_png('test_images/page001.png', 400, 600, 255, 255, 255, 30)  # white border
create_png('test_images/page002.png', 400, 600, 0, 0, 0, 30)       # black border
create_png('test_images/page003.png', 400, 600, 128, 128, 128, 30)  # grey border

# Create CBZ (zip)
with zipfile.ZipFile('test_comic.cbz', 'w', zipfile.ZIP_STORED) as zf:
    zf.write('test_images/page001.png', 'page001.png')
    zf.write('test_images/page002.png', 'page002.png')
    zf.write('test_images/page003.png', 'page003.png')

print("Test CBZ created: test_comic.cbz")
print(f"Size: {os.path.getsize('test_comic.cbz')} bytes")
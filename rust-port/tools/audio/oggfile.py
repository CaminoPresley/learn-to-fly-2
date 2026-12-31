"""Writes Ogg Vorbis files that decode to their exact length in Bevy.

The last page of a Vorbis file says where the audio really ends, and the
decoder trims to it. lewton, which Bevy uses, counts from the previous page and
miscounts when that page ends between a long and a short block, or when there
is no previous page. Loops then come out up to 64 samples long and the flight
layers, which must stay in step, drift apart. Splitting the last page between
two blocks of equal size gives lewton a good place to count from; other
decoders are indifferent.
"""

import io
import struct

import soundfile as sf


def _crc_table():
    table = []
    for i in range(256):
        value = i << 24
        for _ in range(8):
            value = (value << 1) ^ (0x04C11DB7 if value & 0x80000000 else 0)
        table.append(value & 0xFFFFFFFF)
    return table


CRC = _crc_table()


def checksum(page):
    value = 0
    for byte in page:
        value = ((value << 8) & 0xFFFFFFFF) ^ CRC[(value >> 24) ^ byte]
    return value


def pages(data):
    """Yields (offset, end position in samples, lacing table, body)."""
    at = 0
    while at < len(data):
        assert data[at:at + 4] == b"OggS"
        count = data[at + 26]
        lacing = data[at + 27:at + 27 + count]
        body = data[at + 27 + count:at + 27 + count + sum(lacing)]
        yield at, struct.unpack_from("<q", data, at + 6)[0], lacing, body
        at += 27 + count + len(body)


def build_page(header, flags, position, sequence, lacing, body):
    page = bytearray(header[:26]) + bytes([len(lacing)]) + lacing + body
    page[5] = flags
    struct.pack_into("<q", page, 6, position)
    struct.pack_into("<I", page, 18, sequence)
    page[22:26] = bytes(4)
    struct.pack_into("<I", page, 22, checksum(page))
    return bytes(page)


def split_last_page(data):
    every = list(pages(data))
    ident = every[0][3]
    sizes = 1 << (ident[28] & 15), 1 << (ident[28] >> 4)
    offset, end, lacing, body = every[-1]
    position = every[-2][1]

    # Block size of every packet, from the mode bit libvorbis puts second.
    # Packets ending on the last page also get (index, segments, bytes) so far.
    blocks, fresh, ending = [], True, []
    for number, (_, _, table, content) in enumerate(every):
        at = 0
        for segment, size in enumerate(table):
            if fresh:
                blocks.append(sizes[content[at] >> 1 & 1] if size and not content[at] & 1 else None)
            at += size
            fresh = size < 255
            if fresh and number == len(every) - 1:
                ending.append((len(blocks) - 1, segment + 1, at))

    cut = None
    for packet, segments, length in ending[:-1]:
        if blocks[packet - 1]:
            position += (blocks[packet - 1] + blocks[packet]) // 4
        if blocks[packet] == blocks[packet + 1]:
            cut = position, segments, length
    if not cut or cut[0] >= end:
        return data
    position, segments, length = cut
    header = data[offset:offset + 26]
    flags, sequence = header[5], struct.unpack_from("<I", header, 18)[0]
    return (data[:offset]
            + build_page(header, flags & ~4, position, sequence, lacing[:segments], body[:length])
            + build_page(header, 4, end, sequence + 1, lacing[segments:], body[length:]))


def write(path, audio, rate, quality):
    """`quality` is the Vorbis scale, 0 to 1."""
    buffer = io.BytesIO()
    channels = 1 if audio.ndim == 1 else audio.shape[1]
    with sf.SoundFile(buffer, "w", rate, channels, format="OGG", subtype="VORBIS", compression_level=1 - quality) as out:
        for start in range(0, len(audio), 4096):
            out.write(audio[start:start + 4096])
    path.write_bytes(split_last_page(buffer.getvalue()))

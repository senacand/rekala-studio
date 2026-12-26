# SPDX-License-Identifier: MPL-2.0
"""Optional CPU-only helpers for Rekala Studio. No scene, camera, compositor, window or GL context.

An approved project callback can supply one local surface or some geometry.
FBX and WebP are one-time decodes. Serialized jobs are length-delimited so
a script can print diagnostics without interfering with the host.
"""
import hashlib
import io
import json
from pathlib import Path
import struct
import sys
import traceback

sys.path.insert(0, str(Path(__file__).resolve().parent))
_modules = {}
_MAX_IMAGE = 33554432


def pack_geometry(model, metadata=False):
    """Binary geometry in row-major order, including FBX skeletons and morphs."""
    import numpy as np
    buf = io.BytesIO()

    def write(data, dtype='<f4'):
        data = np.ascontiguousarray(data, dtype=dtype)
        if dtype == '<f4' and not np.isfinite(data).all():
            raise ValueError('Non-finite mesh attribute')
        buf.write(data)

    def number(i):
        buf.write(struct.pack('<i', int(i)))

    if metadata:
        header = json.dumps(dict(joints=model.names, parents=model.parents,
                                 morphs=model.morphs, initialYaw=model.initial_yaw),
                            ensure_ascii=False).encode('utf8')
        number(len(header))
        buf.write(header)
    number(len(model.local))
    if len(model.local):
        write(model.root)
        write(model.local)
        write(model.order, '<i4')
    number(len(model.controls))
    write(model.controls, '<i4')
    number(len(model.morphs))
    number(len(model.parts))
    for m in model.parts:
        number(len(m.pos))
        number(m.indices.size)
        number(m.node)
        write(m.rgba)
        number(m.mode == 'BLEND')
        write(m.cutoff if m.mode == 'MASK' else .001)
        number(m.unlit)
        write(m.pos)
        write(m.norm)
        write(m.uv)
        write(m.indices, '<i4')
        number(len(m.image) if m.image else 0)
        if m.image:
            buf.write(m.image)
        number(len(m.skin[2]) if m.skin else 0)
        if m.skin:
            joints, weights, slots, bind = m.skin
            write(joints)
            write(weights)
            write(slots, '<i4')
            write(bind)
        number(len(m.morphs))
        for index, (pos, norm) in m.morphs.items():
            number(index)
            write(pos)
            number(norm is not None)
            if norm is not None:
                write(norm)
        if buf.tell() > 1500000000:
            raise ValueError("Decoded geometry is too large. Split the asset.")
    return buf.getbuffer()


def module(path, expected):
    if path.suffix.lower() != '.py' or path.stat().st_size > 2097152:
        raise ValueError('Unsupported script')
    key = (path, expected)
    if key not in _modules:
        source = path.read_bytes()
        if hashlib.sha256(source).hexdigest() != expected:
            raise ValueError('Reload and review changes to ' + path.name + ' in Scripts')
        scope = {'__name__': 'rekala_object', '__file__': str(path)}
        exec(compile(source, str(path), 'exec'), scope)
        _modules[key] = scope
    return _modules[key]


def handle(q, inputs):
    path = Path(q['path'])
    op = q['op']
    if op == 'fbx' and path.suffix.lower() == '.fbx':
        from studio_import import load_model
        return pack_geometry(load_model(path), metadata=True)
    if op == 'webp' and path.suffix.lower() == '.webp':
        from PIL import Image
        with Image.open(path) as image:
            if image.format != 'WEBP' or max(image.size)>16384 or image.width * image.height > _MAX_IMAGE:
                raise ValueError('Choose a WebP up to 32 megapixels.')
            png = io.BytesIO()
            image.convert('RGBA').save(png, 'PNG', compress_level=1)
            return png.getbuffer()
    fn = module(path, q['hash'])[op]
    args = q['args']
    t = q['t']
    if op == 'mesh':
        from studio_geometry import polygon, Model
        mesh = polygon(fn(t, args))
        return pack_geometry(Model([mesh], [], [], [], [], None, [], []))
    from PIL import Image
    size = q['w'], q['h']
    if min(size) < 1 or size[0] * size[1] > _MAX_IMAGE:
        raise ValueError('Invalid drawing resolution')
    # Python authors see standard Pillow images. Raw texture storage starts at the top.
    images = [Image.frombytes('RGBA', size, b, 'raw', 'RGBA', 0, 1) for b in inputs]
    if op == 'draw':
        result = fn(*size, t, args)
    elif op in ('effect', 'transition'):
        result = fn(*images, t, args)
    else:
        raise ValueError('Unknown object callback')
    if not isinstance(result, Image.Image) or result.size != size:
        raise ValueError(op + '() must return a Pillow image of the requested size')
    return result.convert('RGBA').tobytes('raw', 'RGBA', 0, 1)


def serve(source, sink):
    sys.stdout = sys.stderr
    while True:
        prefix = source.read(4)
        if not prefix:
            return
        length, = struct.unpack('<i', prefix)
        if not 0 < length <= 4194304:
            raise ValueError('Invalid extension request')
        q = json.loads(source.read(length))
        count = {'effect': 1, 'transition': 2}.get(q['op'], 0)
        if count and not 0 < q['w'] * q['h'] <= _MAX_IMAGE:
            raise ValueError('Invalid input size')
        inputs = [source.read(4 * q['w'] * q['h']) for _ in range(count)]
        try:
            result = handle(q, inputs)
            sink.write(struct.pack('<i', len(result)))
            sink.write(result)
            del result
        except Exception as exc:
            traceback.print_exc(file=sys.stderr)
            msg = (Path(q['path']).name + ': ' + str(exc))[:2000].encode('utf-8')
            sink.write(struct.pack('<i', -len(msg)))
            sink.write(msg)
        sink.flush()
        del inputs


if __name__ == '__main__':
    serve(sys.stdin.buffer, sys.stdout.buffer)

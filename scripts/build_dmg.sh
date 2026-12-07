#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT_DIR"

APP_NAME="RustTexture"
BIN_NAME="rust-texture"
BUNDLE_ID="com.arturotramontini.rust-texture"
VERSION="$(awk -F '"' '/^version = / { print $2; exit }' Cargo.toml)"
ARCH="$(uname -m)"

DIST_DIR="$ROOT_DIR/dist"
APP_DIR="$DIST_DIR/${APP_NAME}.app"
STAGING_DIR="$DIST_DIR/dmg-staging"
ICONSET_DIR="$DIST_DIR/AppIcon.iconset"
DMG_PATH="$DIST_DIR/${APP_NAME}-v${VERSION}-${ARCH}.dmg"

echo "==> 1/5 Compilazione release ($BIN_NAME v$VERSION, $ARCH)..."
cargo build --release

echo "==> 2/5 Creazione icona macOS Amanita (AppIcon.icns)..."
rm -rf "$ICONSET_DIR"
mkdir -p "$DIST_DIR" "$ICONSET_DIR"

python3 - "$ICONSET_DIR/base_1024.png" <<'PYEOF'
import math, struct, sys, zlib

W = H = 1024
buf = bytearray(W * H * 4)

def clamp(x, lo=0.0, hi=1.0):
    return lo if x < lo else (hi if x > hi else x)

def blend(idx, r, g, b, a):
    if a <= 0.0:
        return
    a = clamp(a)
    ia = 1.0 - a
    buf[idx]     = int(clamp(buf[idx] * ia + r * 255.0 * a, 0, 255))
    buf[idx + 1] = int(clamp(buf[idx + 1] * ia + g * 255.0 * a, 0, 255))
    buf[idx + 2] = int(clamp(buf[idx + 2] * ia + b * 255.0 * a, 0, 255))
    buf[idx + 3] = int(clamp(buf[idx + 3] + (255.0 - buf[idx + 3]) * a, 0, 255))

pad = 72.0
rad = 210.0
cx, cy = W * 0.5, H * 0.5

# Pallini bianchi sulla cappella Amanita: (x, y, r)
spots = [
    (512.0, 325.0, 52.0),
    (360.0, 395.0, 44.0),
    (665.0, 390.0, 46.0),
    (275.0, 495.0, 34.0),
    (455.0, 470.0, 40.0),
    (585.0, 480.0, 38.0),
    (750.0, 490.0, 32.0),
]

for y in range(H):
    for x in range(W):
        qx = abs(x - cx) - (W * 0.5 - pad - rad)
        qy = abs(y - cy) - (H * 0.5 - pad - rad)
        sd = math.hypot(max(qx, 0.0), max(qy, 0.0)) + min(max(qx, qy), 0.0) - rad
        if sd > 1.5:
            continue
        aa = clamp(0.5 - sd)
        idx = (y * W + x) * 4

        # Sfondo scuro stile studio 3D con sottile griglia UV
        nx = (x - cx) / (W * 0.5)
        ny = (y - cy) / (H * 0.5)
        glow = math.exp(-(nx * nx + ny * ny) * 2.2)
        r = 0.05 + 0.07 * glow
        g = 0.07 + 0.11 * glow
        b = 0.11 + 0.16 * glow
        if (x % 64) < 2 or (y % 64) < 2:
            r += 0.03
            g += 0.05
            b += 0.07
        buf[idx]     = int(clamp(r) * 255)
        buf[idx + 1] = int(clamp(g) * 255)
        buf[idx + 2] = int(clamp(b) * 255)
        buf[idx + 3] = int(aa * 255)

        # Gambo crema con bulbo basale
        if 520.0 <= y <= 835.0:
            t = (y - 520.0) / 315.0
            half_w = 78.0 + 38.0 * (t ** 1.6)
            if y > 790.0:
                half_w *= clamp(1.0 - ((y - 790.0) / 60.0) ** 2, 0.25, 1.0)
            dx = abs(x - cx)
            if dx <= half_w + 1.5:
                sa = clamp(half_w + 1.0 - dx) * aa
                shade = 0.78 + 0.22 * (1.0 - (x - cx + half_w * 0.3) / (half_w * 2.0))
                blend(idx, 0.94 * shade, 0.89 * shade, 0.78 * shade, sa)

        # Lamelle sotto la cappella (ellisse chiara)
        gx = (x - cx) / 295.0
        gy = (y - 555.0) / 62.0
        gd = math.hypot(gx, gy)
        if gd <= 1.02:
            ga = clamp((1.02 - gd) * 40.0) * aa
            ang = math.atan2(y - 555.0, x - cx)
            rib = 0.82 + 0.14 * math.sin(ang * 28.0)
            blend(idx, 0.92 * rib, 0.84 * rib, 0.68 * rib, ga)

        # Cappella Amanita (cupola rossa brillante)
        if y <= 565.0:
            ex = (x - cx) / 325.0
            ey = (y - 565.0) / 345.0
            ed = math.hypot(ex, ey)
            if ed <= 1.01:
                ca = clamp((1.01 - ed) * 45.0) * aa
                light = clamp(0.68 + 0.36 * (1.0 - math.hypot((x - 420.0) / 360.0, (y - 310.0) / 360.0)), 0.52, 1.05)
                cr, cg, cb = 0.92 * light, 0.14 * light, 0.11 * light
                # Pallini bianchi organici
                for sx, sy, sr in spots:
                    d = math.hypot(x - sx, y - sy)
                    if d < sr + 5.0:
                        if d < sr:
                            cr, cg, cb = 0.98, 0.95, 0.86
                        else:
                            cr *= 0.72
                            cg *= 0.72
                            cb *= 0.72
                blend(idx, cr, cg, cb, ca)

        # Bordo sottile dello squircle
        if -6.0 < sd < 1.0:
            blend(idx, 0.55, 0.72, 0.88, clamp(1.0 - abs(sd + 2.5) / 3.5) * 0.45)

def write_png(path, width, height, rgba):
    def chunk(tag, data):
        return struct.pack(">I", len(data)) + tag + data + struct.pack(">I", zlib.crc32(tag + data) & 0xFFFFFFFF)
    raw = bytearray()
    stride = width * 4
    for row in range(height):
        raw.append(0)
        raw.extend(rgba[row * stride : (row + 1) * stride])
    with open(path, "wb") as f:
        f.write(b"\x89PNG\r\n\x1a\n")
        f.write(chunk(b"IHDR", struct.pack(">IIBBBBB", width, height, 8, 6, 0, 0, 0)))
        f.write(chunk(b"IDAT", zlib.compress(bytes(raw), 6)))
        f.write(chunk(b"IEND", b""))

write_png(sys.argv[1], W, H, buf)
PYEOF

BASE_PNG="$ICONSET_DIR/base_1024.png"
for sz in 16 32 128 256 512; do
    sips -z "$sz" "$sz" "$BASE_PNG" --out "$ICONSET_DIR/icon_${sz}x${sz}.png" >/dev/null
    sz2=$((sz * 2))
    sips -z "$sz2" "$sz2" "$BASE_PNG" --out "$ICONSET_DIR/icon_${sz}x${sz}@2x.png" >/dev/null
done
rm -f "$BASE_PNG"

echo "==> 3/5 Assemblaggio bundle ${APP_NAME}.app..."
rm -rf "$APP_DIR"
mkdir -p "$APP_DIR/Contents/MacOS" "$APP_DIR/Contents/Resources"
cp "target/release/$BIN_NAME" "$APP_DIR/Contents/MacOS/$BIN_NAME"
chmod +x "$APP_DIR/Contents/MacOS/$BIN_NAME"
if [ -d "$ROOT_DIR/assets" ]; then
    cp -R "$ROOT_DIR/assets" "$APP_DIR/Contents/MacOS/assets"
fi
iconutil -c icns "$ICONSET_DIR" -o "$APP_DIR/Contents/Resources/AppIcon.icns"
rm -rf "$ICONSET_DIR"

cat > "$APP_DIR/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>CFBundleDevelopmentRegion</key>
    <string>it</string>
    <key>CFBundleDisplayName</key>
    <string>${APP_NAME}</string>
    <key>CFBundleExecutable</key>
    <string>${BIN_NAME}</string>
    <key>CFBundleIconFile</key>
    <string>AppIcon</string>
    <key>CFBundleIdentifier</key>
    <string>${BUNDLE_ID}</string>
    <key>CFBundleInfoDictionaryVersion</key>
    <string>6.0</string>
    <key>CFBundleName</key>
    <string>${APP_NAME}</string>
    <key>CFBundlePackageType</key>
    <string>APPL</string>
    <key>CFBundleShortVersionString</key>
    <string>${VERSION}</string>
    <key>CFBundleVersion</key>
    <string>${VERSION}</string>
    <key>LSMinimumSystemVersion</key>
    <string>12.0</string>
    <key>NSHighResolutionCapable</key>
    <true/>
    <key>NSSupportsAutomaticGraphicsSwitching</key>
    <true/>
</dict>
</plist>
PLIST

echo "==> 4/5 Firma ad-hoc Apple Silicon..."
codesign --force --deep --sign - "$APP_DIR"

echo "==> 5/5 Generazione immagine disco ${DMG_PATH}..."
rm -rf "$STAGING_DIR" "$DMG_PATH"
mkdir -p "$STAGING_DIR"
cp -R "$APP_DIR" "$STAGING_DIR/"
ln -s /Applications "$STAGING_DIR/Applications"

hdiutil create \
    -volname "$APP_NAME" \
    -srcfolder "$STAGING_DIR" \
    -ov \
    -format UDZO \
    "$DMG_PATH"

rm -rf "$STAGING_DIR"
ls -lh "$DMG_PATH"
echo "FATTO: $DMG_PATH"

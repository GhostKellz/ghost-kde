# Maintainer: Christopher Kelley <ckelley@ghostkellz.sh>
pkgname=ghost-kde
pkgver=0.1.0
pkgrel=1
pkgdesc="Tokyo Night Theme Suite for KDE Plasma 6 - Complete theming with CLI/TUI installer"
arch=('x86_64' 'aarch64')
url="https://github.com/ghostkellz/ghost-kde"
license=('MIT')
depends=('qt6-base' 'kvantum')
makedepends=('cargo' 'git')
optdepends=(
    'papirus-icon-theme: Flat Material icon theme'
    'tela-icon-theme: macOS-inspired icon theme'
    'ttf-jetbrains-mono-nerd: Recommended terminal font'
    'sddm: For login screen themes'
    'plymouth: For boot splash theme'
    'grub: For bootloader theme'
    'firefox: For browser theming'
    'ghostty: For Ghostty terminal themes'
    'vivid: For LS_COLORS theming'
    'starship: For Starship prompt theme'
    'bibata-cursor-theme: Recommended cursor theme'
    'yakuake: For dropdown terminal theme'
    'kwin-scripts-krohnkite: Dynamic tiling window manager'
    'kwin-scripts-polonium: Autotile using KWin 6 features'
    'kwin-scripts-kzones: FancyZones-style window snapping'
)
provides=('ghost-kde')
conflicts=('ghost-kde-git')
source=("$pkgname-$pkgver.tar.gz::$url/archive/v$pkgver.tar.gz")
sha256sums=('SKIP')

prepare() {
    cd "$pkgname-$pkgver"
    export RUSTUP_TOOLCHAIN=stable
    cargo fetch --locked --target "$(rustc -vV | sed -n 's/host: //p')"
}

build() {
    cd "$pkgname-$pkgver"
    export RUSTUP_TOOLCHAIN=stable
    export CARGO_TARGET_DIR=target
    cargo build --frozen --release --all-features
}

package() {
    cd "$pkgname-$pkgver"

    # Install binary
    install -Dm755 "target/release/$pkgname" "$pkgdir/usr/bin/$pkgname"

    # Install .desktop file
    install -Dm644 "$pkgname.desktop" "$pkgdir/usr/share/applications/$pkgname.desktop"

    # Install icons
    for size in 16 24 32 48 64 128 256 512; do
        if [ -f "assets/icons/$pkgname-$size.png" ]; then
            install -Dm644 "assets/icons/$pkgname-$size.png" \
                "$pkgdir/usr/share/icons/hicolor/${size}x${size}/apps/$pkgname.png"
        fi
    done

    # Install theme assets to /usr/share/ghost-kde
    install -dm755 "$pkgdir/usr/share/$pkgname"

    # Aurorae window decorations
    cp -r aurorae "$pkgdir/usr/share/$pkgname/"

    # Plasma desktop themes
    cp -r plasma "$pkgdir/usr/share/$pkgname/"

    # Kvantum themes
    cp -r kvantum "$pkgdir/usr/share/$pkgname/"

    # Color schemes
    cp -r color-schemes "$pkgdir/usr/share/$pkgname/"

    # Konsole profiles
    cp -r konsole "$pkgdir/usr/share/$pkgname/"

    # Look and Feel packages
    cp -r look-and-feel "$pkgdir/usr/share/$pkgname/"

    # SDDM themes
    cp -r sddm "$pkgdir/usr/share/$pkgname/"

    # Ghostty terminal themes
    cp -r ghostty "$pkgdir/usr/share/$pkgname/"

    # Vivid LS colors
    cp -r vivid "$pkgdir/usr/share/$pkgname/"

    # Firefox browser themes
    cp -r firefox "$pkgdir/usr/share/$pkgname/"

    # Plymouth boot splash
    cp -r plymouth "$pkgdir/usr/share/$pkgname/"

    # GRUB bootloader theme
    cp -r grub "$pkgdir/usr/share/$pkgname/"

    # Shell integration (zsh/p10k/starship)
    cp -r shell "$pkgdir/usr/share/$pkgname/"

    # Yakuake skin
    cp -r yakuake "$pkgdir/usr/share/$pkgname/"

    # Tiling configs (Krohnkite/KZones)
    cp -r tiling "$pkgdir/usr/share/$pkgname/"

    # Wallpapers
    cp -r wallpapers "$pkgdir/usr/share/$pkgname/"

    # Presets (KWin, panel layouts, shortcuts)
    if [ -d presets ]; then
        cp -r presets "$pkgdir/usr/share/$pkgname/"
    fi

    # License
    install -Dm644 LICENSE "$pkgdir/usr/share/licenses/$pkgname/LICENSE"

    # Documentation
    install -Dm644 README.md "$pkgdir/usr/share/doc/$pkgname/README.md"
    if [ -d docs ]; then
        cp -r docs "$pkgdir/usr/share/doc/$pkgname/"
    fi
}

export const version = '0.1.0';
// From support/Info.plist: LSMinimumSystemVersion is 14.0. scripts/release-macos.sh builds one
// universal app for both chips.
export const macos = 'macOS 14 or later';
export const chips = 'Apple silicon';
export const origin = 'https://glide.rasmic.xyz';
export const repo = 'https://github.com/emanuellikesdesign/glide-clean-speech';
export const releases = 'https://github.com/emanuellikesdesign/glide-clean-speech-releases';
// Collaborators choose the current DMG under Assets on the private release page.
// GitHub returns 404 here for visitors who have not been invited.
export const dmg = `${releases}/releases/latest`;

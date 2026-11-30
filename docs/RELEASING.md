# 릴리즈 절차 (수동, GitHub Actions 없음)

릴리즈 바이너리는 로컬에서 빌드해 직접 올립니다.

## 1. 툴체인
- Rust(stable) + 타깃 `x86_64-pc-windows-gnu`
- Linux에서 Windows 교차 빌드: `mingw-w64` (`gcc-mingw-w64-x86-64`)

```
rustup target add x86_64-pc-windows-gnu
sudo apt install gcc-mingw-w64-x86-64
```

## 2. 빌드
`.cargo/config.toml`에 링커와 정적 CRT 설정이 들어 있습니다.

```
cargo build --release                                  # Linux
cargo build --release --target x86_64-pc-windows-gnu   # Windows
mkdir -p dist
cp target/release/simplecoder dist/simplecoder-linux-x86_64
cp target/x86_64-pc-windows-gnu/release/simplecoder.exe dist/simplecoder-windows-x86_64.exe
(cd dist && sha256sum simplecoder-* > SHA256SUMS.txt)
```

## 3. 릴리즈 업로드 (GitHub CLI)
```
git tag v1.0.0 && git push origin v1.0.0
gh release create v1.0.0 dist/* --title "simplecoder v1.0.0" --notes-file docs/RELEASE_NOTES_v1.0.0.md
```
웹에서 하려면 Releases > Draft a new release 에서 `dist/` 파일들을 끌어다 놓으세요.

## 4. 확인
- 릴리즈 파일을 새로 받아 `enc` → `dec` 왕복 테스트
- `sha256sum -c SHA256SUMS.txt`

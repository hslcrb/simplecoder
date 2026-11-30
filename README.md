# simplecoder

아주 단순한 비밀번호 기반 파일 암호화/복호화 도구입니다. Rust 단일 실행파일, 설치 불필요.
A tiny password-based file encryptor. One portable executable, no install.

- **AES-256-GCM** 인증 암호화 (변조 감지)
- **Argon2id** 키 유도 (64 MiB, 3 passes) — 무작위 대입 공격 방어
- 비밀번호를 모르면 열 수 없습니다. **복구 기능은 없습니다.**

## 다운로드

[Releases](../../releases) 에서 받으세요.

| 파일 | 대상 |
|---|---|
| `simplecoder-windows-x86_64.exe` | Windows 10/11 (64bit) |
| `simplecoder-linux-x86_64` | Linux x86_64 (glibc 2.34+) |
| `SHA256SUMS.txt` | 체크섬 |

## 사용법

```
simplecoder enc <파일>    # 암호화 -> <파일>.scd
simplecoder dec <파일>.scd  # 복호화 -> <파일>
```

비밀번호는 실행 중 프롬프트로 입력합니다(화면에 표시 안 됨). 암호화 시 두 번 입력합니다.

```
$ simplecoder enc secret.pdf
Password:
Confirm :
done: secret.pdf.scd

$ simplecoder dec secret.pdf.scd
Password:
done: secret.pdf
```

Windows: 명령 프롬프트/PowerShell에서 `simplecoder-windows-x86_64.exe enc secret.pdf`.
Linux: `chmod +x simplecoder-linux-x86_64` 후 실행.

## 동작 규칙

- 원본 파일은 **삭제하지 않습니다.** 필요하면 직접 안전하게 지우세요.
- 출력 파일이 이미 있으면 덮어쓰지 않고 중단합니다.
- 비밀번호가 틀리거나 파일이 손상/변조되면 실패하고, 불완전한 출력 파일은 남기지 않습니다.
- 파일 하나씩만 처리합니다(폴더는 먼저 zip/tar로 묶으세요).

## 주의 (꼭 읽으세요)

1. **비밀번호를 잊으면 데이터는 영구히 사라집니다.** 백도어도 복구 수단도 없습니다.
2. 보안은 비밀번호 강도에 달려 있습니다. 긴 문장형 비밀번호(예: 단어 5개 이상)를 쓰세요.
3. 파일 이름·크기(대략)는 숨겨지지 않습니다. 내용만 보호합니다.
4. 감사(audit)를 받은 소프트웨어가 아닙니다. 중요한 용도라면 검증된 도구(age, GPG 등)도 고려하세요.

자세한 설계는 [docs/DESIGN.md](docs/DESIGN.md), 위협 모델은 [docs/SECURITY.md](docs/SECURITY.md),
개발 기록은 [docs/DEVLOG.md](docs/DEVLOG.md).

## 직접 빌드

```
cargo build --release
# 결과: target/release/simplecoder
```

릴리즈 바이너리 빌드/배포 절차는 [docs/RELEASING.md](docs/RELEASING.md). (GitHub Actions는 사용하지 않습니다.)

## 라이선스

MIT

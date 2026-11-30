# 세계 시계 위젯 (Windows / macOS)

한국(Seoul) · 헝가리(Tata) · 미국 동부(New Jersey) 시간을 40×60mm 바탕화면 위젯으로 표시합니다.

- 날짜 `11. 30. (월)` + `오전 10:20` + 한국 기준 시차 `(-8h)`, 날짜가 다르면 `(-1d -14h)`
- 각 도시의 실제 일출/일몰로 낮(하늘색 + 해) / 밤(차콜 + 달 + 반짝이는 별) 자동 전환
- 서머타임 자동 반영 (헝가리 -7h, 미국 동부 -13h)
- 바탕화면 전용: 항상 다른 창 뒤에 위치, 작업표시줄/Dock에 아이콘 없음
- 왼쪽 드래그로 이동(위치 자동 저장), 오른쪽 클릭 → 종료

## 빌드

1. Rust 설치: https://rustup.rs
2. 이 폴더에서:

**Windows**
```
cargo build --release
```
→ `target\release\world-clock-widget.exe`

**macOS**
```
bash macos/make-app.sh
```
→ `target/WorldClock.app` (응용 프로그램 폴더로 옮겨서 사용)

처음 실행 시 "확인되지 않은 개발자" 경고가 나오면: 앱을 우클릭 → 열기.

**GitHub에서 자동 빌드**: 이 폴더를 GitHub 저장소에 올리면 `.github/workflows/build.yml`이
Windows `.exe`와 macOS `.app`(Intel+Apple Silicon)을 만들어 Actions → Artifacts에 올립니다.

## 부팅 시 자동 실행

- **Windows**: `Win + R` → `shell:startup` → 열린 폴더에 exe 바로가기 넣기
- **macOS**: 시스템 설정 → 일반 → 로그인 항목 → `+` → WorldClock.app

## 기타

- 미리보기 PNG: `world-clock-widget --png preview.png 2026-11-30T01:20:00Z`
- 위치 저장 파일: Windows `%APPDATA%\world-clock-widget\position.txt`,
  macOS `~/Library/Application Support/world-clock-widget/position.txt` (지우면 오른쪽 위로 초기화)
- 글꼴: Windows 맑은 고딕, macOS Apple SD Gothic Neo (시스템 기본 글꼴 사용)
- 크기는 화면 배율 100%(96 DPI) 기준 40×60mm이며, 배율 설정에 맞춰 자동으로 확대됩니다.
- Windows에서 `Win + D`(바탕화면 보기)를 누르면 다른 창과 함께 잠시 숨겨질 수 있습니다.

## 코드 구조

| 파일 | 역할 |
|---|---|
| `src/clock.rs` | 도시 목록, 시간/날짜 문자열, 시차, 태양 고도 계산 (도시 변경은 `CITIES`) |
| `src/render.rs` | 위젯 디자인(SVG) 생성 및 resvg 렌더링, 색상(`DAY`/`NIGHT`) |
| `src/platform.rs` | Windows/macOS 바탕화면 레벨, 둥근 모서리 |
| `src/main.rs` | 창, 드래그, 위치 저장, 종료 메뉴 |

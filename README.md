# log-rs

간단한 로그 출력 러스트 라이브러리입니다.

## Dependencies

* `time`: <https://github.com/inggull/time-rs>

## Example

```rust
fn main() {
    // INFO
    log::info!("Information Message");

    // WARNING
    log::warning!("Warning Message");

    // ERROR
    log::error!("Error Message");

    // DEBUG
    log::debug!("Debug Message");
}
```

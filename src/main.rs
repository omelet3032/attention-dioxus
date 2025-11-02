use std::time::Duration;
use std::time::SystemTime;

use dioxus::prelude::*;

const MAIN_CSS: Asset = asset!("/assets/main.css");

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    rsx! {
    document::Stylesheet { href: MAIN_CSS }
    Textarea{}
    Timer {}
    }
}

#[component]
fn Textarea() -> Element {
    let mut text_content = use_signal(|| String::from(""));

    rsx! {

         div {
                // 2. textarea 요소를 만듭니다.
                textarea {
                    class: "editor-textarea",

                    // 3. 'value' 속성에 Signal의 현재 값을 연결합니다.
                    //    이렇게 하면 Signal의 값이 바뀔 때마다 textarea의 내용도 자동으로 업데이트됩니다.
                    value: "{text_content}",

                    // 4. 'oninput' 이벤트 핸들러를 설정합니다.
                    //    사용자가 키보드를 입력할 때마다 이 코드가 실행됩니다.
                    oninput: move |event| {
                        // event.value()는 textarea의 새로운 전체 텍스트입니다.
                        // Signal의 값을 새로운 텍스트로 업데이트합니다.
                        text_content.set(event.value());
                    }
                }

            }

    }
}

#[component]
fn Timer() -> Element {
    let mut time_display = use_signal(|| String::from("05:00"));
    rsx! {
        div {
            id: "timer-button", // CSS 스타일링을 위한 ID

            // 시간 표시
            div {
                id: "time-display",
                "{time_display}"
            }

            // 시작 버튼
            button {
                class: "start-button",
                onclick: move |_| {
                    
                },
            }
        }
    }
}

// 초를 "분:초" 형식으로 변환하는 헬퍼 함수
fn format_time(total_seconds: u64) -> String {
    let minutes = total_seconds / 60;
    let seconds = total_seconds % 60;
    format!("{:02}:{:02}", minutes, seconds)
}


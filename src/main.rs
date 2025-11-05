use dioxus::html::geometry::euclid::num::Ceil;
use std::fmt::Display;
use std::fmt::Formatter;
use std::time::{Duration, Instant};
use tokio::time::sleep;

use dioxus::prelude::*;

const MAIN_CSS: Asset = asset!("/assets/main.css");

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    rsx! {
        document::Stylesheet { href: MAIN_CSS }
        // 최상위 div에 app-container 클래스를 추가합니다.
        div {
            class: "app-container",
            main {
                class: "editor",
                textarea {
                    class: "editor-textarea",
                }
            }
            Timer {}
        }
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
    let mut timer = use_signal(|| PomoTimer::new(Duration::from_secs(10)));

    use_coroutine(move |mut _rx: UnboundedReceiver<()>| {
        to_owned![timer];
        async move {
            loop {
                timer.with_mut(|t| t.update());
                sleep(Duration::from_millis(200)).await;
                /*
                   사용자가 정지를 누르면 코루틴 비동기가 멈춰야 한다.
                   if 사용자 정지 {
                       timer.stop();
                       if 사용자 시작 {
                           timer.start();
                       }
                   }
                */
                
            }
        }
    });

    rsx! {
        div {
            id: "timer-button", // CSS 스타일링을 위한 ID

            // 시간 표시
            div {
                id: "time-display",
                "{timer}"
            }

            // 시작 버튼
            button {
                class: "start-button",
                onclick: move |_| {
                   timer.with_mut(|t| t.start()); 
                },
                "start😎"
            }


        }
    }
}

#[derive(Clone, Copy)]
struct PomoTimer {
    work_duration: Duration,
    deadline: Instant,
    state: PomoTimerState,
}

#[derive(Clone, Copy, PartialEq)]
enum PomoTimerState {
    Working,
    Inactive,
}

impl PomoTimer {
    fn new(work_duration: Duration) -> Self {
        let deadline = Instant::now() + work_duration;

        Self {
            work_duration,
            deadline,
            state: PomoTimerState::Inactive,
        }
    }

    fn update(&mut self) {
        if self.state == PomoTimerState::Working && self.time_left().is_zero() {
            self.state = PomoTimerState::Inactive;
        }
    }

    fn time_left(&self) -> Duration {
        self.deadline.saturating_duration_since(Instant::now())
    }

    fn start(&mut self) {
        self.deadline = Instant::now() + self.work_duration;
        self.state = PomoTimerState::Working;
    }
}

impl Display for PomoTimer {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        let total_seconds = self.time_left().as_secs_f64().ceil() as u64;
        let minutes = total_seconds / 60;
        let seconds = total_seconds % 60;
        write!(f, "{:02}:{:02}", minutes, seconds)
    }
}

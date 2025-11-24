use dioxus::prelude::*;
use futures_util::StreamExt;
use std::fmt::Display;
use std::fmt::Formatter;
use std::time::{Duration, Instant};
use tokio::time::sleep;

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
    let initial_duration = Duration::from_secs(10);
    let timer = use_signal(|| PomoTimer::new(initial_duration));

    let tx = use_coroutine(move |mut rx: UnboundedReceiver<TimerCommand>| {
        to_owned![timer];

        async move {
            while let Some(TimerCommand) = rx.next().await {
                match TimerCommand {
                    TimerCommand::Start => {
                        // pomotimerstate -> working &&
                        if timer.read().state == PomoTimerState::Inactive {
                            timer.with_mut(|t| t.start());
                        } else if timer.read().state == PomoTimerState::Paused {
                            // restart가 와야 한다
                            // timer.with_mut(|t| t.pause());
                            continue;
                        }

                        loop {
                            if let Ok(Some(command)) = rx.try_next() {
                                match command {
                                    TimerCommand::Pause => {
                                        timer.with_mut(|t| t.pause());
                                        break;
                                    }
                                    TimerCommand::Stop => {
                                        timer.with_mut(|t| t.stop());
                                        break;
                                    }
                                    _ => {}
                                }
                            }

                            timer.with_mut(|t| t.update());

                            if timer.read().state == PomoTimerState::Inactive {
                                break;
                            }

                            sleep(Duration::from_millis(200)).await;
                        }
                    }
                    _ => {}
                }
                // stop()시 break만나면 여기로 빠져나오는데 여기에 PomoTimer new()로 초기화하는건 어
                if timer.read().state == PomoTimerState::Paused {
                    continue;
                    // 남은 시간을 유지한채로 대기
                } else if timer.read().state == PomoTimerState::Inactive {
                    timer.set(PomoTimer::new(initial_duration));
                }
                // 만약 시간이 다 된거면
                // timer.write().reset(initial_duration);
                // timer.with_mut(|t| t.reset(initial_duration));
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

            button {
                class: "start-button",
                onclick: move |_| {
                    let current_state = timer.read().state;

                    if current_state == PomoTimerState::Working {
                        tx.send(TimerCommand::Pause);
                    } else  {
                        tx.send(TimerCommand::Start);
                    }
                },

                {
                    match timer.read().state {
                        PomoTimerState::Working => "pause🤣",
                        PomoTimerState::Inactive => "start😎",
                        PomoTimerState::Paused =>"resume🔥",
                    }
                }
            }

            button {
                class:"stop-button",
                onclick: move |_| tx.send(TimerCommand::Stop),
                "Stop"
            }


        }
    }
}

enum TimerCommand {
    Start,
    Stop,
    Pause,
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
    Paused,
    Inactive,
}

impl PomoTimer {
    fn new(work_duration: Duration) -> Self {
        Self {
            work_duration: work_duration,
            deadline: Instant::now(),
            state: PomoTimerState::Inactive,
        }
    }

    fn reset(&mut self) {
        self.state = PomoTimerState::Inactive;
        // self.work_duration = self.initial_duration;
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
        self.deadline += self.work_duration;
        self.state = PomoTimerState::Working;
    }

    fn stop(&mut self) {
        /*
           초기화 로직이 필요
        */
        // self.deadline = Instant::now() + self.work_duration;
        // self.work_duration = self.initial_duration;

        self.state = PomoTimerState::Inactive;
    }

    fn pause(&mut self) {
        // self.time_left();
        self.state = PomoTimerState::Paused;
    }
}

impl Display for PomoTimer {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        let time_left = match self.state {
            PomoTimerState::Working => self.time_left(),
            PomoTimerState::Inactive => self.work_duration,
            PomoTimerState::Paused => self.time_left(),
        };

        let total_seconds = time_left.as_secs_f64().ceil() as u64;
        let minutes = total_seconds / 60;
        let seconds = total_seconds % 60;
        write!(f, "{:02}:{:02}", minutes, seconds)
    }
}

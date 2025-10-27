use dioxus::prelude::*;

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    let mut text_content = use_signal(|| String::from("여기에 글을 작성하세요..."));

    rsx! {

         div {
                class: "app-container",

                h1 { "Dioxus 글쓰기 앱" }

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

                // 5. (디버깅용) 현재 Signal에 저장된 내용을 실시간으로 보여주는 부분
                div {
                    class: "preview-area",
                    h3 { "실시간 미리보기:" }
                    p { "{text_content}" }
                }
            }

    }
}

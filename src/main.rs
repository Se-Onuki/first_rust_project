/// 引数に文字列を入れて､その文字列に応じたSystemコマンドを実行するWindows用Rustプログラム
fn execute_command(command: &str) {
    // Windows環境でのみコンパイルされ実行される
    #[cfg(target_os = "windows")]
    {
        use std::process::Command;
        // 引数に応じたコマンドを実行
        let status = Command::new("cmd.exe") // cmd.exeを起動
            .arg("/c") // コマンドを実行するための引数
            .arg(command) // 引数として渡されたコマンドを実行
            .status(); // コマンドの実行

        // match文 : match文はRustのパターンマッチング構文で､結果に応じた処理を行う
        // https://doc.rust-jp.rs/book-ja/ch06-02-match.html

        // match文で実行結果を確認
        match status {
            Ok(s) => {
                if s.success() {
                    println!("Command executed successfully: {}", command);
                } else {
                    println!("Command failed with status: {}", s);
                }
            }
            Err(e) => {
                println!("Failed to execute command: {}. Error: {}", command, e);
            }
        }
        // Ok() と Err() は Result 型のバリアントで､
        // Ok() は成功した場合の値を､Err() はエラーの場合の値を表す
        // Ok(s) そのものがenumの要素として定義されていて､sはC++におけるtemplate引数として定義されている｡
        // Err(e) も同様にenumの要素として定義されていて､eはC++におけるtemplate引数として定義されている｡
        // https://doc.rust-jp.rs/book-ja/ch09-02-recoverable-errors-with-result.html
    }
}

// Windows環境でコンソールがすぐ閉じないようにする関数
fn pause() {
    // このコードはWindows環境でのみコンパイルされ実行される
    #[cfg(target_os = "windows")]
    {
        // Windows環境でコンソールがすぐ閉じないようにする
        execute_command("pause");
    }
}

// Rustのメイン関数
fn main() {
    // とりあえず Hello, world! を表示するだけのプログラム
    println!("Hello, world!");

    // Windows環境でコンソールがすぐ閉じないようにする
    pause();
}

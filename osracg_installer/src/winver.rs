use std::io::{self,Write};
use std::process::{Command,exit};
use std::fs;
#[tokio::main]
async fn main(){
	print!("Make Sure You Have Internet Connection When Running This Installer\n");
	print!("Are you willing to install the latest osracg? [Y(Enter)/N]");
	io::stdout().flush().unwrap();
	let mut input:String=String::new();
	io::stdin().read_line(&mut input).unwrap();
	input=input.trim().to_string();
	if input.to_lowercase()=="n"{
		exit(0);
	}
	let latest_version:String=format!("v{}",reqwest::get("https://raw.githubusercontent.com/cocohungandyaya/osracg/refs/heads/main/version_pull.txt").await.unwrap_or_else(|err|{eprint!("Error!\n{}",err);exit(1);}).text().await.unwrap_or_else(|err|{eprint!("Error!\n{}",err);exit(1);})).trim().to_string();
	print!("Now Downloading the lastest version of osracg({})...\n",&latest_version);
	let latest_link:String=format!("https://github.com/cocohungandyaya/osracg/releases/download/{}/osracg.exe",&latest_version);
	let latest_release=reqwest::get(latest_link.clone()).await.unwrap_or_else(|err|{eprint!("Error!\n{}",err);exit(1);}).bytes().await.unwrap_or_else(|err|{eprint!("Error!\n{}",err);exit(1);});
	print!("Done!\n");
	print!("Now extracting it...\n");
	fs::write("osracg.exe",&latest_release);
	print!("Done!\n");
	print!("Now moving osracg to path...\n");
	let home=dirs::home_dir().expect("Cant Get Home Directory");
    print!("{}\n",format!("\"{}/.osracg\"",&home.display()));
	let result=Command::new("cmd").args(["/C","mkdir",&format!("{}\\.osracg",&home.display())]).status().unwrap();
	let result=Command::new("setx").args(["PATH",&format!("%PATH%;{}\\.osracg",&home.display())]).status().unwrap();
	let current_directory:String=std::env::current_dir().expect("Can't get current directory path!").display().to_string();
	let result=Command::new("cmd").args(["/C","move",&format!("{}\\osracg.exe",&current_directory),&format!("{}\\.osracg",&home.display())]).status().unwrap();
	print!("Done!\n");
	print!("Press Enter To Exit...");
	io::stdout().flush().unwrap();
	io::stdin().read_line(&mut input).unwrap();
}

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
	let latest_link:String=format!("https://github.com/cocohungandyaya/osracg/releases/download/{}/osracg",&latest_version);
	let latest_release=reqwest::get(latest_link.clone()).await.unwrap_or_else(|err|{eprint!("Error!\n{}",err);exit(1);}).bytes().await.unwrap_or_else(|err|{eprint!("Error!\n{}",err);exit(1);});
	print!("Done!\n");
	print!("Now extracting it...\n");
	fs::write("osracg",&latest_release);
	print!("Done!\n");
	print!("Now Getting Permission to run...\n");
	let result=Command::new("chmod").args(["+x","osracg"]).status().unwrap();
	if !result.success(){
		print!("fail to gain permission,please do it manually and restart the installer...");
		io::stdin().read_line(&mut input).unwrap();
		exit(0);
	}
	print!("Done!\n");
	print!("Now moving osracg to path...\n");
	let home=dirs::home_dir().expect("Cant Get Home Directory");
	let result=Command::new("mkdir").args(["-p",".local/bin"]).current_dir(&home).status().unwrap();
	env_perm::check_or_set("PATH",format!("{}/.local/bin",&home.display())).expect("FAIL TO FIND PATH");
	let current_directory:String=std::env::current_dir().expect("Can't get current directory path!").display().to_string();
	let result=Command::new("mv").args([&format!("{}/osracg",&current_directory),".local/bin"]).current_dir(&home).status().unwrap();
	print!("Done!\n");
	print!("Press Enter To Exit...");
	io::stdout().flush().unwrap();
	io::stdin().read_line(&mut input).unwrap();
}

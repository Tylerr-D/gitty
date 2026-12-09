use git2::Repository;

pub fn open_repo(){
    let _repo = Repository::open(".")
        .expect("didnt open");

    println!("opened")
}
use::std::collections::HashMap;
use std::io;
use std::fs;
use serde::{Serialize,Deserialize};
use serde_json;
use prettytable::{Table,row};

const FILE_NAME: &str = "students.json";


#[derive(Serialize, Deserialize, PartialEq, Eq, Hash,Debug,Clone)]
#[serde(rename_all = "lowercase")]
enum Subject {
    Math,
    Science,
    History,
    English,
}

#[derive(Serialize,Deserialize,Debug,Clone)]
struct Student {
    name: String,
    age: u8,
    grades: HashMap<Subject,f32>,
}

impl Student
{
    fn new(name:String,age: u8,maths: f32,science: f32,history: f32,english: f32) -> Self
    {
        Self {name: name,age:  age,grades: HashMap::from([(Subject::Math,maths),(Subject::Science,science),(Subject::History,history),(Subject::English,english)])}
    }
}

fn load_students() -> Result<HashMap<u32, Student>, Box<dyn std::error::Error>> {
    let content = fs::read_to_string(FILE_NAME)?;
    if content.trim().is_empty() {
        Ok(HashMap::new())
    } else {
        Ok(serde_json::from_str(&content)?)
    }
}

fn save_students(students: HashMap<u32,Student>)
{
    let json = serde_json::to_string_pretty(&students).unwrap();
    fs::write(FILE_NAME,json).unwrap();
}

fn read_string(prompt: &str) -> String {
    let mut input = String::new();
    println!("{}",prompt);
    io::stdin().read_line(&mut input).unwrap();

    input.trim().to_string()
}
fn read_int(prompt: &str, max: u8, error_message: &str) -> u8 {
    loop {
        println!("{}", prompt);
        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();
        
        match input.trim().parse::<u8>() {
            Ok(value) if value <= max => return value,
            Ok(_) => println!("{}", error_message),
            Err(_) => println!("Please enter a valid number"),
        }
    }
}

fn add_student() {
    let student: Student = input_student();
    println!("Current Dir: {:?}", std::env::current_dir().unwrap());
    let mut students = load_students().unwrap();
    let next_roll = students.keys().max().unwrap_or(&0) + 1;
    students.insert(next_roll,student);
    save_students(students);
    println!{"this student roll number is {}",next_roll};
}

fn delete_student() {
    let mut roll_input = String::new();
    println!("enter the roll no.:");
    io::stdin().read_line(&mut roll_input).unwrap();
    let roll:u32 = roll_input.trim().parse().unwrap();
    let mut students = load_students().unwrap();
    let student = students.contains_key(&roll);
    match student {
        true=>{
            let deleted_student = students.remove(&roll);
            save_students(students);
            println!("deleted student successfully:{:#?}",deleted_student);

        },
        false => { println!("student doesnt exists"); }
    }
}

fn display_all()
{
    let students = load_students().unwrap();
    let mut table = Table::new();
    table.add_row(row!["Roll","Name","Age","Grades"]);
    for (roll,student) in &students
    {
        let grades_str = student.grades.iter().map(|(k,v)| format!("{:?}; {}",k,v)).collect::<Vec<_>>().join(" , ");

        table.add_row(row![roll,student.name,student.age,grades_str]);
    }
    table.printstd();
}
fn display_student()
{
    let mut roll_input = String::new();
    println!("enter the roll no.:");
    io::stdin().read_line(&mut roll_input).unwrap();
    let roll: u32 = roll_input.trim().parse().unwrap();
    let students = load_students().unwrap();
    let student = students.get(&roll);
    match student
    {
        Some(student) => { println!(
                    "Student's name: {}\nage: {}\ngrades:\n{}\n",
                    student.name,
                    student.age,
                    student
                        .grades
                        .iter()
                        .map(|(k, v)| format!("{:?}: {}", k, v))  
                        .collect::<Vec<_>>()
                        .join("\n")                             
                );
                }
        None => {println!("student doesnt exist!!")}
    }

}

fn top_scorer(subject: Subject)
{
    let students = load_students().unwrap();
    let mut max_score: f32 = 0.;
    let mut max_roll:Option<u32> = None;
    for (roll,student) in &students {
        if let Some(score) = student.grades.get(&subject) {
            if *score>max_score
            {
                max_score = *score;
                max_roll = Some(*roll);
            }
        }
    }

    match max_roll
    {
        Some(roll) => {
            let s = &students[&roll];
            println!("Top scorer in {:?}: {} (Roll {}) with {}", subject, s.name, roll, max_score);
        },
        None => {println!("No Student found for subject: {:?}",subject);}
    }
    
}
fn overall_topper()
{
    let students = load_students().unwrap();
    let mut max_score: f32 = 0.;
    let mut max_roll:Option<u32> = None;
    for (roll,student) in &students {
        let mut sum:f32 = 0.;
        for (_,score) in &student.grades
        {
            sum += score;
        }
        if sum>max_score
        {
            max_score = sum;
            max_roll = Some(*roll);
        }

    }

    match max_roll
    {
        Some(roll) => {
            let s = &students[&roll];
            println!("Top scorer in overall: {} (Roll {}) with {}", s.name, roll, max_score);
        },
        None => {println!("No Student found");}
    }
}

fn find_topper()
{
    let mut topper_input = String::new();
    println!("top scorer of what?
    1. Maths
    2. Science
    3. History
    4. English
    5. Overall top scorer");
    io::stdin().read_line(&mut topper_input).unwrap();
    let topper:u32 = topper_input.trim().parse().unwrap();
    match topper
    {
        1 => top_scorer(Subject::Math),
        2 => top_scorer(Subject::Science),
        3 => top_scorer(Subject::History),
        4 => top_scorer(Subject::English),
        5 => overall_topper(),
        _ => println!("wrong input!!")
    }
}

fn average_score()
{
    let mut roll_input = String::new();
    println!("enter the student roll no.:");
    io::stdin().read_line(&mut roll_input).unwrap();

    let roll:u32 = roll_input.trim().parse().unwrap();

    let students = load_students().unwrap();
    let student = students.get(&roll);
    match student
    {
        Some(student) => {

            let sum = student.grades.values().fold(0.,|acc,v|acc+v);
            let average = sum/student.grades.len() as f32;
            println!("student's name: {}
            age: {}
            has average score of: {}",student.name,student.age,average);
        },
        None =>{println!("no student found")}
    }
}

fn update_student()
{
    let mut roll_input = String::new();
    println!("enter the student roll no.");
    io::stdin().read_line(&mut roll_input).unwrap();
    let roll: u32 = roll_input.trim().parse().unwrap();

    let mut students = load_students().unwrap();
    match students.contains_key(&roll)
    {
        true => {
            let new_student = input_student();
            let _ = students.insert(roll,new_student);
            let json = serde_json::to_string_pretty(&students).unwrap();
            fs::write(FILE_NAME,json).unwrap();
            let print_student = &students[&roll];
            println!("updated student with name:{}
            age:{}
            grades:{}",print_student.name,print_student.age,print_student
                        .grades
                        .iter()
                        .map(|(k, v)| format!("{:?}: {}", k, v))   
                        .collect::<Vec<_>>()
                        .join("\n"))                             
        },
        false => {println!("student doesnt exist")}
    }
    save_students(students);
}

fn input_student() -> Student{
    let name = read_string("enter name: ");
    let age = read_int("enter age: ",18,"too old");
    let maths_grade = read_int("enter your maths grade",100,"wrong input");
    let science_grade = read_int("enter your science grade",100,"wrong input");
    let history_grade = read_int("enter your history grade",100,"wrong input");
    let english_grade = read_int("enter your english grade",100,"wrong input");
    let student:Student = Student::new(name,age,maths_grade as f32,science_grade as f32,history_grade as f32,english_grade as f32);
    student
}
fn main() {
    loop {
         println!(" please enter 1 of the options
        1. add a student 
        2. delete a student 
        3. update a student 
        4. display all students data 
        5. display a student based on name 
        6. top scorer 
        7 average marks of a student 
        8. exit
        ");
        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();
            match input.trim() {
                "1" => {add_student()},
                "2" => {delete_student()},
                "3" => {update_student()},
                "4" => {display_all()},
                "5" => {display_student()},
                "6" => {find_topper()},
                "7" => {average_score()},
                "8" => break,
                _ => {println!("wrong input!!")}
            }
    }
}

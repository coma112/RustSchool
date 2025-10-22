struct Student {
    id: u32,
    name: String,
    grades: Vec<u8>,
    age: u8
}

struct School {
    students: Vec<Student>,
    school_name: String
}

impl Student {
    fn new(id: u32, name: String, age: u8) -> Student {
        Student { id, name, grades: vec!(), age }
    }

    fn add_grade(&mut self, grade: u8) {
        self.grades.push(grade);
        println!("Grade added!");
    }

    fn average_grade(&self) -> Option<f64> {
        let avg = self.grades.iter().sum::<u8>() as f64 / self.grades.len() as f64;

        if avg != 0.0 {
            Some(avg)
        } else {
            None
        }
    }

    fn is_passing(&self) -> bool {
        let avg = self.grades.iter().sum::<u8>() as f64 / self.grades.len() as f64;

        avg >= 2.0
    }

    fn count_failing_grades(&self) -> u32 {
        let mut count = 0;

        for grade in &self.grades { // & - el létrehozom
            if *grade == 1 { // *-al pedig feloldom!!! mivel ezzel érem el azt az értéket amire rámutatok
                count += 1;
            }
        }

        count
    }
}

impl School {
    fn new(school_name: String) -> School {
        School { school_name, students: vec!() }
    }

    fn enroll_student(&mut self, student: Student) {
        println!("Student {} enrolled!", student.name);
        self.students.push(student);
    }

    fn remove_student(&mut self, id: u32) -> Option<Student> {
        if let Some(pos) = self.students.iter().position(|s| s.id == id) {
            Some(self.students.remove(pos))
        } else {
            None
        }
    }

    fn find_student_by_id(&self, id: u32) -> Option<&Student> {
        if let Some(pos) = self.students.iter().position(|s| s.id == id) {
            Some(&self.students[pos])
        } else {
            None
        }
    }

    fn get_honor_students(&self) -> Vec<String> {
        let mut honored = vec!();

        for student in &self.students {
            if student.average_grade() >= Option::from(4.5) {
                honored.push(student.name.clone());
            }
        }

        honored
    }

    fn get_class_average(&self) -> Option<f64> {
        if self.students.is_empty() {
            return None;
        }

        let mut sum = 0.0;
        let mut count = 0;

        for student in &self.students {
            if let Some(avg) = student.average_grade() {
                sum += avg;
                count += 1;
            }
        }

        if count > 0 {
            Some(sum / count as f64)
        } else {
            None
        }
    }

    fn youngest_student(&self) -> Option<String> {
        let mut youngest_age = 0;
        let mut youngest_student = "";

        for student in &self.students {
            if student.age < youngest_age {
                youngest_age = student.age;
                youngest_student = &student.name;
            }
        }

        if youngest_student != "" {
            Some(youngest_student.to_string())
        } else {
            None
        }
    }

    fn print_students(&self) {
        for student in &self.students {
            println!("({}) - Név => {} | Kor => {} | Jegyek: {}", student.id, student.name, student.age, student.grades
                .iter()
                .map(|g| g.to_string())
                .collect::<Vec<String>>()
                .join(", "));
        }
    }
}

fn main() {
    let mut school = School::new("Petőfi Sándor Gimnázium".to_string());

    let mut student1 = Student::new(1, "Kiss Anna".to_string(), 16);
    student1.add_grade(5);
    student1.add_grade(4);
    student1.add_grade(5);

    let mut student2 = Student::new(2, "Nagy Péter".to_string(), 15);
    student2.add_grade(3);
    student2.add_grade(2);
    student2.add_grade(4);

    school.enroll_student(student1);
    school.enroll_student(student2);

    school.print_students();

    let honor_students = school.get_honor_students();
    println!("Kitüntetett diákok: {:?}", honor_students);
}

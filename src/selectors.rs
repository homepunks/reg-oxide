use thirtyfour::By;

pub fn username_field() -> By {
    By::Name("name")
}
pub fn password_field() -> By {
    By::Name("pass")
}
pub fn submit_button() -> By {
    By::Name("op")
}

pub fn course_registration_link() -> By {
    By::XPath("//*[text()='Course registration']")
}

pub fn search_input() -> By {
    By::Id("titleText-inputEl")
}
pub fn search_button() -> By {
    By::Id("show_courses_button-btnIconEl")
}
pub fn open_badge() -> By {
    By::XPath("//*[text()='OPEN']")
}

pub fn add_to_selected() -> By {
    By::XPath("//a[contains(@class,'green-button') and contains(text(),'Add to Selected Courses')]")
}

pub fn already_selected() -> By {
    By::XPath("//*[text()='SELECTED COURSE']")
}
pub fn already_registered() -> By {
    By::XPath("//*[contains(text(),'COURSE REGISTERED')]")
}

pub fn no_priority() -> By {
    By::XPath("//*[contains(text(),'not in the current priority')]")
}

pub fn instructor_permission() -> By {
    By::XPath("//*[contains(text(),\"Instructor's Permission Required\")]")
}

pub fn course_chip(code_upper: &str) -> By {
    By::XPath(format!("//span[contains(text(),'{code_upper}')]"))
}

pub fn section_input(value: &str, kind: &str) -> By {
    By::XPath(format!(
        "//input[@value='{value}' and contains(@name,'{kind}')]"
    ))
}

pub fn register_button() -> By {
    By::XPath("//a[contains(@class,'green-button') and contains(text(),'Register')]")
}

pub fn waitlist_accept() -> By {
    By::Id("button-1006-btnIconEl")
}
pub fn dialog_close() -> By {
    By::Id("button-1005-btnIconEl")
}

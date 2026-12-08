use askama::Template; 
use serde::Deserialize;

#[derive(Deserialize)]
struct Project {
    name: String
}


#[derive(Template)] 
#[template(path = "projects_list.html")]                         
pub struct ProjectsListTemplate {
    projects: Vec<Project>
}


impl ProjectsListTemplate {
    pub fn new () -> Self {
        let projects_json = std::fs::read_to_string("data/projects.json").unwrap();
        let projects: Vec<Project> = serde_json::from_str(&projects_json).unwrap();

        Self {
            projects: projects
        }
    }

    pub fn generate(&self) -> String {
        self.render().unwrap()
    }
}
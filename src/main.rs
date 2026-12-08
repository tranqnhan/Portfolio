use askama::Template; 

mod projects;
mod projects_list;

#[derive(Template)] 
#[template(path = "index.html")]                         
struct IndexTemplate {
    projects_html: String,
    projects_list_html: String
}


fn main() {
    let projects = projects::ProjectsTemplate::new();
    let projects_list = projects_list::ProjectsListTemplate::new();

    let index = IndexTemplate { 
        projects_html: projects.generate(),
        projects_list_html: projects_list.generate()
    };

    std::fs::write("index.html", index.render().unwrap())
        .expect("Unable to write to index.html");
}
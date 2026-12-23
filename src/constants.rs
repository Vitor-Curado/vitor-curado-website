pub mod routes {
    pub const HOME: &str = "/";
    pub const TAGS: &str = "/tags";
    pub const REVIEWS: &str = "/reviews";
    pub const TAGS_SLUG: &str = "/tags/{slug}";
    pub const BLOG_POST: &str = "/{slug}";
    pub const CONTACT: &str = "/contact";
    pub const DOCS: &str = "/docs";
    pub const LOGIN: &str = "/login";

    pub const ADMIN: &str = "/admin";
    pub const ADMIN_POSTS: &str = "/admin/posts";
    pub const ADMIN_NEW_POST: &str = "/admin/posts/new";
    pub const ADMIN_POST: &str = "/admin/posts/{id}";
    pub const ADMIN_DELETE_POST: &str = "/admin/posts/{id}/delete";
    pub const ADMIN_PUBLISH_POST: &str = "/admin/posts/{id}/publish";
    pub const ADMIN_UNPUBLISH_POST: &str = "/admin/posts/{id}/unpublish";
}

pub mod titles {
    pub const HOME: &str = "BuildHaven — Stories & Ideas";
    pub const BLOG: &str = "Blog — BuildHaven";
    pub const TAGS: &str = "Tags — BuildHaven";
    pub const REVIEWS: &str = "Reviews";
    pub const RECIPES: &str = "Recipes";
    // Docs
    pub const CONTACT: &str = "Contact — BuildHaven";
    pub const LOGIN: &str = "Login — BuildHaven";
}

pub mod descriptions {
    pub const HOME: &str = "BuildHaven is a personal website built from scratch. Explore stories, ideas, quotes and more.";
    pub const BLOG: &str = "Read BuildHaven's blog for personal stories, software development, thoughtful essays, and ideas from a developer building things from scratch.";
    pub const TAGS: &str = "Explore BuildHaven by topic and discover posts organized by tags, from software development and technology to personal stories and ideas.";
    pub const REVIEWS: &str = "Reviews, WIP";
    pub const RECIPES: &str = "Recipes, WIP";
    pub const DOCS: &str = "Explore BuildHaven's documentation, technical notes, and stories about building software with Rust, TypeScript, and modern web technologies.";
    pub const CONTACT: &str = "Get in touch with Vitor Curado through BuildHaven.";
    pub const LOGIN: &str = "Sign in to BuildHaven.";
}

pub mod icons {
    pub const HOME: &str = "home.svg";
    pub const BLOG: &str = "blog.png";
    pub const TAGS: &str = "tag.svg";
    pub const REVIEWS: &str = "rating.svg";
    pub const RECIPES: &str = "cook.svg";
    pub const DOCS: &str = "blog.png";

    pub const LOGIN: &str = "login.svg";
    pub const THEME: &str = "theme.svg";
    pub const LANGUAGE: &str = "language.svg";

    pub const RESUME: &str = "resume.svg";
    pub const SOFTWARE: &str = "software.svg";
    pub const EMAIL: &str = "email.svg";
    pub const CONTACT: &str = "contact.svg";
}

pub mod contact_information {
    pub const EMAIL: &str = "vitorbmcurado@proton.me";
    pub const LINKEDIN: &str = "https://www.linkedin.com/in/vitor-curado/";
    pub const GITHUB: &str = "https://github.com/Vitor-Curado";
    pub const WHATSAPP: &str = "https://wa.me/16477817484";
    pub const INSTAGRAM: &str =
        "https://www.instagram.com/vicurado?avpt=MTRldmRsNjFjcGc2ZA%3D%3D&utm_source=qr";
    pub const DISCORD: &str = "https://discord.gg/qdCWpVw8";
    pub const STEAM: &str = "https://steamcommunity.com/id/vitorbmcurado";
}

pub mod cookies {
    pub const SESSION_TOKEN: &str = "session_token";
    pub const SESSION_ID: &str = "session_id";
}

pub mod locales {
    pub const ENGLISH: &str = "en";
    pub const FRENCH: &str = "fr";
}

pub mod paths {
    pub const VITE: &str = "build/Vite";
    pub const CSS: &str = "build/static/css";
    pub const VITE_MANIFEST: &str = "build/Vite/.vite/manifest.json";
}

pub mod errors {
    pub const SESSION_ERROR: &str = "Session error";
    pub const MISSING_ASSET: &str = "Missing asset";
    pub const CONFIG_ERROR: &str = "Configuration error";
    pub const BAD_REQUEST: &str = "Bad request";
    pub const NOT_FOUND: &str = "Not found";
    pub const UNAUTHORIZED: &str = "Unauthorized";
    pub const INTERNAL: &str = "Internal server error";
}

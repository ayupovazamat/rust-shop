use laravel::prelude::*;

use crate::http::handlers::seo;

pub fn routes(route: &mut Router) {
    route.get("/", seo::home);
    route.get("/product/{product}", seo::product_detail);

    route.get("/sitemap.xml", seo::sitemap);
    route.get("/robots.txt", seo::robots);

    route.fallback(async || laravel::abort(404));
}

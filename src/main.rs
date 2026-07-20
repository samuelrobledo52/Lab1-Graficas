use raylib::prelude::*;

fn fill_polygon(image: &mut Image, contours: &[&[(i32, i32)]], color: Color, width: i32, height: i32) {
    let mut min_y = i32::MAX;
    let mut max_y = i32::MIN;
    for contour in contours {
        for &(_, y) in *contour {
            if y < min_y { min_y = y; }
            if y > max_y { max_y = y; }
        }
    }
    min_y = min_y.max(0);
    max_y = max_y.min(height - 1);

    for y in min_y..=max_y {
        let yc = y as f64 + 0.5;
        let mut xs: Vec<f64> = Vec::new();

        for contour in contours {
            let n = contour.len();
            for i in 0..n {
                let (x1, y1) = contour[i];
                let (x2, y2) = contour[(i + 1) % n];
                let (x1, y1, x2, y2) = (x1 as f64, y1 as f64, x2 as f64, y2 as f64);

                if (y1 <= yc && yc < y2) || (y2 <= yc && yc < y1) {
                    let x = x1 + (yc - y1) * (x2 - x1) / (y2 - y1);
                    xs.push(x);
                }
            }
        }

        xs.sort_by(|a, b| a.partial_cmp(b).unwrap());

        let mut i = 0;
        while i + 1 < xs.len() {
            let x_start = xs[i].round() as i32;
            let x_end = xs[i + 1].round() as i32;
            for x in x_start.max(0)..=x_end.min(width - 1) {
                image.draw_pixel(x, y, color);
            }
            i += 2;
        }
    }
}

fn draw_outline(image: &mut Image, points: &[(i32, i32)], color: Color) {
    let n = points.len();
    for i in 0..n {
        let (x1, y1) = points[i];
        let (x2, y2) = points[(i + 1) % n];
        image.draw_line(x1, y1, x2, y2, color);
    }
}

fn main() {
    let width = 800;
    let height = 450;

    let mut new_image = Image::gen_image_color(width, height, Color::RAYWHITE);

    let poly1: Vec<(i32, i32)> = vec![
        (165, 380), (185, 360), (180, 330), (207, 345), (233, 330),
        (230, 360), (250, 380), (220, 385), (205, 410), (193, 383),
    ];

    let poly2: Vec<(i32, i32)> = vec![
        (321, 335), (288, 286), (339, 251), (374, 302),
    ];

    let poly3: Vec<(i32, i32)> = vec![
        (377, 249), (411, 197), (436, 249),
    ];

    let poly4: Vec<(i32, i32)> = vec![
        (413, 177), (448, 159), (502, 88), (553, 53), (535, 36), (676, 37), (660, 52),
        (750, 145), (761, 179), (672, 192), (659, 214), (615, 214), (632, 230), (580, 230),
        (597, 215), (552, 214), (517, 144), (466, 180),
    ];

    let poly5_hole: Vec<(i32, i32)> = vec![
        (682, 175), (708, 120), (735, 148), (739, 170),
    ];

    fill_polygon(&mut new_image, &[&poly1], Color::new(230, 60, 60, 255), width, height);
    draw_outline(&mut new_image, &poly1, Color::WHITE);

    fill_polygon(&mut new_image, &[&poly2], Color::new(46, 204, 113, 255), width, height);
    draw_outline(&mut new_image, &poly2, Color::BLACK);

    fill_polygon(&mut new_image, &[&poly3], Color::new(52, 152, 219, 255), width, height);
    draw_outline(&mut new_image, &poly3, Color::WHITE);

    fill_polygon(&mut new_image, &[&poly4, &poly5_hole], Color::new(155, 89, 182, 255), width, height);
    draw_outline(&mut new_image, &poly4, Color::GOLD);
    draw_outline(&mut new_image, &poly5_hole, Color::GOLD);

    let output_file_name = "out.png";
    new_image.export_image(output_file_name);

    println!("Image saved successfully as '{}'!", output_file_name);
}
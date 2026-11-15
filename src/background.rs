use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Style},
    text::{Line, Text},
    widgets::Paragraph,
    Frame,
};

//                      ¡WARNING PRESERVE WHITESPACE!
 pub const ASTOLFO_TOP: &str = r#"
⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⢀⣤⠶⣶⣤⣔⣶⡶⣦⣤⣠⣶⡄⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀
⠀⠀⠀⠀⠀⠀⠀⠀⢀⣴⣯⡏⠉⣴⣿⢿⢿⣿⢷⣶⣍⡻⣇⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀
⠀⠀⠀⠀⢠⡶⢤⣴⣿⠟⠀⢁⡞⠛⡟⢣⠐⢳⡀⠈⢻⣯⡺⢦⡀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀
⠀⠀⠀⠀⢸⣇⣾⣟⠎⠀⢠⡞⠀⡀⢀⠆⠀⠀⣧⠀⡀⠹⡳⣦⣿⡦⣄⡀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀
⠀⠀⠀⠀⡸⣻⣟⡟⠀⠀⢸⠁⢀⢧⢸⡾⡀⠶⣿⡿⣳⣅⣼⢻⠙⢿⡶⢤⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀
⠀⠀⠀⠞⠉⡿⢡⢡⠀⠀⣿⠀⣿⣯⣭⣹⢝⡊⢸⠚⢻⠝⢺⣗⢆⣸⡷⣄⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀
⠀⠀⠀⠀⢠⢳⣮⣣⣤⣄⡟⣇⡿⣻⡿⣿⠉⠻⣜⠐⠿⣛⡻⠿⠿⠵⡳⣿⣧⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀
⠀⠀⠀⢀⡿⢻⢡⡿⣼⡃⢡⠈⣴⠈⠒⠋⠀⠀⠐⠀⠀⠀⠌⡟⡦⣌⡉⠻⡉⢣⡀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀
⠀⠀⠀⢸⠃⢹⣾⠀⢹⣷⡜⣷⣿⣧⠀⠀⢴⠞⠛⣿⠀⢀⢧⡜⡟⠀⠉⠓⢄⡀⠈⠓⠤⣀⠀⠀⠀⠀⠀⠀⠀
⠀⠀⠀⠈⠀⢸⢹⡆⢸⣿⡛⡷⣝⣽⠳⢦⣌⡓⠀⣢⠔⡡⢻⡋⠀⠀⠀⠀⠀⠑⢦⡀⠀⠀⠑⠢⣄⠀⠀⠀⠀
⠀⠀⠀⠀⠀⠈⣼⢇⡼⠿⣿⣿⡿⣿⡄⠀⠀⢹⢉⡰⠛⠁⠈⠁⠀⠀⠀⠀⠀⠀⠀⠙⢶⡀⠀⠀⠀⠙⠢⡀⠀
⠀⠀⠀⠀⠀⢏⣞⠝⠀⠀⠸⣿⣿⡺⣮⣤⢀⣘⠓⠶⣶⡔⢶⣖⢤⡤⠤⠤⠠⣖⢲⣦⡤⠽⢦⡀⠀⠀⠀⠘⣆
⠀⠀⠀  ⣾⡾⠀⠀⠀⢀⠚⣿⣷⡈⠻⣆⡈⠁⢁⣈⣇⠘⣿⣄⠀⠀⠀⠀⢸⠈⡿⡇⠀⠀⠉⠀⠀⠀⠀⢸
⠀⠀⠀ ⣫⠟⡇⠀⠀⠀⠘⠀⠈⠻⣿⣶⣾⣽⣲⣗⠋⢻⣦⣿⠀⠀⠀⠀⠀⢠⣤⣆⡧⠤⠤⠄⠤⠐⠒⠂⠁
⠀⠀  ⢯⡎⠀⠀⠀⠀⠀⣴⠁⠀⠀⠉⠙⢟⠻⠿⣿⣼⡟⣬⠂⣧⠴⠐⠂⠚⠋⠛⠀⠀⠀⠀⠀⠀⠀⠀⠀
⠀⠀  ⣿⡖⠒⠂⠀⠒⡳⠀⠀⠀⠀⠀⠈⠑⠚⠓⣟⣉⣳⠀⢱⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀
"#;

/*

This is the middle section that we rendered
in specifically on the start page paragraph.

⠀⠀⣿⡧⢺⢻⣿⣿⣓⣲⣾⠇⠀⠀⠀⠀⠀⠀⠀⠀⠀⡇⡇⠫⣆⠸⠄⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀
⠀⠀⡻⡅⠊⣶⡇⠀⠀⠀⢸⡆⠀⠀⠀⠀⠀⠀⠀⠀⢀⡇⠀⠀⠸⡀
*/

//                      ¡WARNING PRESERVE WHITESPACE!
pub const ASTOLFO_BOTTOM: &str = r#"
⠀⠀    ⠈⡇⠀⠀⠀⢸⢇⠀⠀⠀⠀⠀⠀⠀⠀⠘⣴⡀⠀⠀⢸⡀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀
⠀⠀    ⣐⡏⠀⠀⠀⣼⡸⠀⠀⠀⠀⠀⠀⠀⠀⠀⢣⠱⡄⠀⡟⣷⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀
⠀⠀⠀   ⣯⠀⠀⠀⡟⡇⠀⠀⠀⠀⠀⣀⣀⡀⠤⠬⢆⡿⣄⣃⡈⡄⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀
⠀⠀⠀⠀  ⣿⠀⠀⠀⢱⣷⠈⠉⠉⠉⠉⠀⠀⠀⠀⠀⠘⠁⢸⠧⠞⠃⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀
⠀⠀⠀⠀⠀⠈⠯⣆⠀⢀⡴⠁⠀⠀⠀⠀⠀⠀⠀⠀⢀⠆⠀⢀⡎⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀
⠀⠀⠀⠀⠀⠀⠀⠈⣳⠟⣦⡀⠀⠀⠀⠀⠀⠀⠀⠀⡿⠀⠀⢸⡃⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀
⠀⠀⠀⠀⠀⠀⢠⡾⢇⠀⠀⠉⠓⠲⠤⠤⠤⠤⠤⠤⠤⠲⢲⣻⡁⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀
⠀⠀⠀⠀⠀⣰⠏⠀⡸⠓⢵⣀⡀⠀⠀⠀⠀⠀⠀⠀⠀⢀⣨⣼⣇⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀
⠀⠀⠀⢀⣾⠛⢀⡞⠁⠀⠀⡞⠉⠉⠉⠁⡖⠀⠈⠹⡍⠉⠈⠙⣞⣆⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀
⠀⢠⡴⡟⠉⠀⡾⠀⠀⠀⡸⠀⠀⠀⠀⢠⠇⠀⠀⠀⡇⠀⠀⠀⠘⡜⢦⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀
⢸⣿⡽⠀⠀⡰⠁⠀⠀⢰⠃⠀⠀⠀⠀⣼⠄⠀⠀⠀⢱⡄⠀⠀⠀⠹⣄⢳⡀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀
⢨⣿⣄⠀⣴⠃⠀⠀⢀⡏⠀⠀⠀⠀⠀⣯⠀⠀⠀⠀⢸⣳⠀⠀⠀⠀⠙⣦⢝⣶⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀
⠀⠻⢿⣿⣥⣀⡀⠀⡼⠀⠀⠀⠀⠀⠀⣇⠀⠀⠀⠀⠀⡟⢇⠀⢀⠀⣀⣌⣿⡃⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀
⠀⠀⠸⠟⠙⢻⣿⣶⣿⣿⣷⣶⣤⣀⣰⡿⣿⣶⣶⣦⣤⣼⣾⠿⠛⠛⠋⠉⠉⢳⡀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀
⠀⠀⠀⠀⠀⠀⢧⠉⠙⠁⠈⠉⠛⠛⠚⠛⢀⡇⠉⢯⠙⠉⠁⠀⠀⠀⠀⠀⠀⠀⢣⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀
"#;

//                      ¡WARNING PRESERVE WHITESPACE!
pub const HOT_GIRL: &str = r#"
⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⣠⡶⠛⠻⡆⠀⡠⢤⠖⠀⠀⠀⠀⠀⠀⠀⠀⠀
⠀⠀⠀⠀⠀⡀⠀⠀⠀⠀⠀⠀⣀⣰⣿⠀⠀⣼⣧⠎⣠⣎⠤⣤⠆⠀⠀⠀⠀⠀⠀⠀
⠀⠀⠀⠀⣾⢉⢿⣶⣤⣴⣶⣿⣿⣿⣧⣀⣸⣿⠟⢉⡇⣴⠊⠀⢀⡔⠒⠖⢦⡀⠀⠀
⠀⠀⠀⠀⢹⣷⢀⣾⣿⣿⣿⣿⣿⣿⣧⣄⠈⢹⡰⣽⣿⡟⠓⠈⢹⠂⣴⣾⢙⡧⡀⠀
⠀⠀⠀⠀⠀⢉⣿⡿⢿⣟⣻⣷⣿⣿⣿⣿⣿⡍⠀⣸⣿⣿⣿⣿⣷⣶⠉⣷⡿⠛⢇⠀
⠀⠀⠀⠀⢀⣾⣿⣿⣿⣿⣿⡿⣿⣿⣿⣿⣿⣿⣦⣿⣿⣿⣿⡟⠁⠀⠋⠉⢧⠀⠈⢢
⠀⠀⠤⣤⡾⣿⣿⣿⣿⣿⣿⠗⣒⣛⣻⣿⣿⣿⣿⣿⣿⣿⣿⣄⠄⠀⠀⠀⠈⢇⠀⠀
⠀⠀⠀⠀⣸⣿⣿⣿⣿⢿⡿⠻⠻⡿⢿⣿⣿⣿⠟⠙⣿⣿⣿⣤⡤⠀⠀⠀⠀⠸⡀⠀
⠀⠀⠀⠀⣟⢸⣿⣿⣿⣿⡇⠀⠀⠀⢉⣿⣿⡅⣈⣽⣿⠋⠉⠀⡄⠀⠀⠀⠀⠀⠃⠀
⠀⠀⠀⠀⠈⠀⠻⣿⣷⠻⠀⠀⠀⠀⠸⣿⣟⡳⣿⣿⠻⠦⠀⡰⠁⠀⠀⠀⣀⠠⠖⠀
⠀⠀⠀⠀⠀⣰⣿⣿⡟⠓⢌⡻⠂⠀⢠⡋⣼⡁⢿⢯⣣⠤⠴⠤⠤⠔⠚⠉⠀⠀⠀⠀
⠀⠀⠀⠀⢸⣹⠟⠀⠀⠀⠀⠈⠢⠒⣹⡏⢡⡷⠾⡿⡏⠀⠀⠀⠀⠀⠀⠀⠀⠀⡀⠐
⠀⠀⠀⠀⣷⣟⠁⠀⠀⢀⢔⡾⠋⠉⠟⣝⣃⣧⡼⠁⣧⡴⠀⠀⣀⣠⡤⠖⠂⠁⠀⠀
⠀⠀⠀⠀⠳⣿⣦⡀⣀⣾⣋⣤⠔⢒⢶⢫⠻⣭⡉⢢⡅⢠⣶⡟⠉⠁⠀⠀⠀⠀⠀⠀
⠀⠀⠀⠀⠀⠘⠷⡽⠋⢡⠖⠁⡔⠁⢸⠈⠀⢨⢛⣦⠛⣏⡽⠀⠀⠀⠀⠀⠀⠀⠀⠀
⠀⠀⠀⠀⠀⢠⣞⠀⡀⠀⠀⡌⠀⠀⠈⠀⡀⠉⠛⠁⠀⠙⡇⠀⠀⠀⠀⠀⠀⠀⠀⠀
⠀⠀⠀⠀⠀⠀⠉⡿⠛⠟⠺⠓⠶⠛⠻⠶⢷⣶⠶⠷⣶⠚⠉⠀⠀⠀⠀⠀⠀⠀⠀⠀
⠀⠀⠀⠀⠀⠀⢰⠁⠀⠀⠀⠀⠀⠀⠀⠀⠀⠂⣸⣹⠃⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀
⠀⠀⠀⠀⠀⠀⡎⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⢰⡽⠁⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀
⠀⠀⠀⠀⠀⠀⡇⠀⠀⠀⠀⠀⠀⠀⠠⠀⢠⡞⠁⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀
⠀⠀⠀⠀⠀⠀⢻⠀⠀⠀⠀⠀⠀⠀⠀⠘⢿⡇⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀
⠀⠀⠀⠀⠀⠀⢸⠀⠀⠀⠀⠀⠀⠀⠀⠀⠸⣧⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀
⠀⠀⠀⠀⠀⡰⢻⠀⢰⡀⠀⠀⠀⠀⠀⠀⡜⠉⠱⣄⠀⠀⣰⣿⡄⠀⠀⠀⠀⠀⠀⠀
⠀⠀⠒⢤⢮⣀⣠⣧⠀⢷⠀⠀⠀⠀⠀⢠⠇⠀⠀⠈⠢⣤⣿⣿⢷⠀⠀⠀⠀⠀⠀⠀
⠀⠠⢴⣁⡀⠹⡋⢹⡆⠘⠁⠀⠀⠀⠀⢸⠀⠀⠀⠀⣀⣈⣻⣟⣸⠀⠀⠀⠀⠀⠀⠀
⢸⠅⠋⠙⠒⠯⣄⣸⢧⠀⠀⠀⠀⠀⠀⣸⣴⣶⣿⣿⣿⣿⣿⣿⣇⠀⠀⠀⠀⠀⠀⠀
⠚⠲⡀⠀⣄⡙⣶⣿⣾⣷⣶⣶⣾⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣆⠀⠀⠀⠀⠀⠀
⠀⠀⠈⠳⠿⠟⠉⢿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⠀⠀⠀⠀⠀⠀
⠀⠀⠀⠀⠀⠀⠀⢸⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⠀⠀⠀⠀⠀⠀
⠀⠀⠀⠀⠀⠀⠀⢸⣿⣿⣿⣿⣿⣿⡿⠋⠉⠁⠀⠀⠀⠀⠀⢹⣿⠇⠀⠀⠀⠀⠀⠀
⠀⠀⠀⠀⠀⠀⠀⠀⡏⠳⣌⡉⢉⠟⠁⠀⠀⠀⠀⠀⠀⠀⠀⠈⡜⠀⠀⠀⠀⠀⠀⠀
⠀⠀⠀⠀⠀⠀⠀⠀⡇⠀⠀⠉⡟⠀⠀⠀⠀⠀⠀⠀⠀⠀⢀⡼⠀⠀⠀⠀⠀⠀⠀⠀
⠀⠀⠀⠀⠀⠀⠀⠀⡇⠀⠀⡸⠀⠀⠀⠀⠀⠀⠀⠀⠀⣠⠞⠀⠀⠀⠀⠀⠀⠀⠀⠀
"#;

//                      ¡WARNING PRESERVE WHITESPACE!
pub const FELIX_ARGYLE: &str = r#"⠀⠀⡀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀
⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⣠⠊⢣⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀
⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⡴⠉⢠⠘⢆⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀
⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⢠⢄⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⡘⠀⢸⢻⠀⠺⢆⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀
⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠘⣆⠑⡢⢄⡀⠀⠀⠀⠀⠀⠀⠀⠀⠀⢰⠕⠒⠛⠀⣇⠀⠈⢢⢀⣀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀
⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⢰⣟⣆⠀⠀⠀⠋⠖⣢⣀⠀⣀⡀⠠⢤⡏⢣⡀⠀⠀⠸⡄⠀⠀⣻⣽⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀
⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⢈⡾⠈⢦⡀⠀⠀⢀⡠⣼⠟⠁⣄⠀⠀⠁⢀⡟⠀⣀⠀⢳⠀⠀⢸⢸⡇⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀
⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⢰⣛⡁⠀⠀⠙⢦⠔⣡⠊⠀⠀⠀⠈⠁⢤⠀⠈⠉⠉⠁⠑⠺⠇⠀⠈⣾⡇⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀
⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠈⢹⠉⡏⣠⠋⡴⠁⠀⠀⠀⠀⡇⢸⠈⢧⠀⠀⠀⠀⡟⠒⠤⣀⣀⣀⣱⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀
⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠱⡱⠣⢰⠃⡀⠀⠀⠀⢀⡇⡼⡄⠈⢇⠀⠀⠀⠹⡄⠀⢹⡇⠀⢈⠳⡀⠀⠀⠀⠀⠀⠀⠀⠀
⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⢠⠇⢰⢺⠰⡇⠀⠀⠀⣼⣾⠁⠹⡄⠘⡄⠠⠀⠀⢇⣰⠋⣟⢄⣸⠀⢡⠀⠀⠀⠀⠀⠀⠀⠀
⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⡇⠃⣸⣸⣷⣇⠀⢀⣸⠟⣁⣤⣤⡘⣾⠁⠀⠀⠀⢠⣇⣀⣿⣆⣙⣦⠀⡆⠀⠀⠀⠀⠀⠀⠀
⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⢀⣧⠀⣿⠇⣌⣟⢦⠏⠁⠈⢿⣿⣿⢸⢸⠀⠀⡀⠀⣾⣿⣸⣿⢻⡣⣻⠿⢾⠀⠀⠀⠀⠀⠀⠀
⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⡧⢻⣀⢸⣾⣿⣿⠀⠀⠀⠀⠘⠓⠁⠀⡾⢀⡔⠁⠀⠛⢉⡉⠙⠃⠹⠏⢠⢸⠀⠀⠀⠀⠀⠀⠀
⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⡴⡇⠈⢿⣌⣟⠛⢃⠀⠀⠀⠀⠀⠀⠀⣼⣵⠋⠀⠀⠀⠀⣸⠀⠀⢠⠀⣰⡞⡞⠀⠀⠀⠀⠀⠀⠀
⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠙⣿⡄⡀⠉⢻⠀⠀⢀⡀⢀⡀⠀⠀⠈⠁⡏⠀⠀⠀⠀⣰⡗⠀⢀⡞⣰⣿⡕⠁⠀⠀⠀⠀⠀⠀⠀
⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠉⠳⣱⠀⠸⡄⠀⢿⡿⠛⢻⠀⠀⠀⠀⡇⡀⠀⣠⣾⠟⢀⣴⣿⠞⡡⠋⠀⠀⠀⠀⠀⠀⠀⠀⠀
⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⢹⡼⢰⠙⢦⡈⢧⣀⡼⠀⠀⢀⡠⢾⣧⢾⣿⣤⢾⢯⡴⠙⠶⠁⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀
⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠘⢮⡧⢈⢿⣦⠤⢤⣴⠚⠉⠀⠈⠋⠈⢻⡵⠛⠉⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀
⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠉⠚⠁⠳⠼⠿⣇⣀⣡⠤⠶⠲⢮⢇⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀
⢀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⢀⣤⠾⠸⠐⣿⣿⡛⠉⠙⠳⢿⡤⣀⣀⣀⠀⠀⠀⠀⠀⠀⠀⠀⣷⠤⣿
⢸⡽⣦⣄⡀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⢀⡠⠤⠒⣾⠋⠥⠤⠬⠤⣧⣀⣧⠤⠤⠤⠄⠘⣯⠉⠉⠙⢷⡄⠀⠀⠀⠙⣄⠈⠙⠽
⠀⢻⡄⠉⠛⠷⣦⣀⠀⠀⠀⠀⠀⠀⠀⠀⢠⠋⠀⠀⠀⣿⠀⠀⠀⠀⢀⡞⣿⣽⣧⡀⠀⠀⠀⣿⠀⠀⠀⠈⣷⠀⠀⠀⠀⠙⠻⣉⠁
⠀⠀⠻⣆⠀⠀⠀⠙⠷⣄⠀⠀⠀⠀⠀⠀⡇⠀⣄⠀⠀⡏⠀⠀⠀⠠⡾⣿⡏⢻⡿⠛⠀⠀⠀⣿⡀⢰⠃⠀⢸⡆⠀⠀⠀⠀⠀⠚⢛
⠀⠀⠀⢹⣄⠀⠀⠀⠄⠘⣷⡀⠀⠀⠀⢀⠇⠀⠈⡆⢀⣧⠔⢑⠦⠤⢄⣬⣡⠤⣥⣰⣋⠵⠯⣌⣇⡇⠀⠀⠀⡇⠀⠀⠀⠀⢀⢿⠈
⠀⠀⠀⠀⢷⠀⠀⠀⠠⠀⠘⣷⡀⠀⠀⢸⠀⠀⠀⢸⡏⡵⠋⠁⠉⠑⢮⡉⣆⣸⡡⠋⠀⠀⠀⠈⢧⡎⠀⠀⠀⢱⠀⠀⠀⠀⣼⠃⠀
⠀⠀⠀⠀⠘⣆⠀⠐⡊⢤⡀⠸⣧⠀⠀⡞⠀⠀⠀⡰⡿⠀⠀⠀⠀⠀⠀⠈⢾⡿⠁⠀⠀⠀⠀⠀⢸⣹⣴⡶⣶⣿⡆⠀⠀⡼⠃⠀⠀
⣠⣤⠀⠀⠀⣽⡆⠀⠉⠸⣆⠀⢿⡄⢠⠧⣀⣀⡀⢱⡇⠀⠀⠀⠀⠀⠀⢀⣸⣇⣀⣀⣀⣀⣀⣀⣼⣯⠴⠾⠋⠙⣿⣀⠎⠀⠀⠀⣰
⠻⣧⡄⠀⠀⠁⠳⡄⠁⠀⠸⣄⢸⢧⡼⢧⣀⣀⢙⡯⣧⣀⣠⡴⠶⢻⠛⠻⢿⣿⡛⠁⢏⠏⠙⠻⡻⣼⠀⠀⠀⠀⣹⠏⠀⠀⠀⢠⠇
⠀⠀⠙⢷⣤⡀⠀⠘⠲⣄⢀⠘⣾⢻⡷⠬⣀⡘⢻⢃⡼⠋⡰⠀⠀⡆⠀⠀⠙⣿⠁⠀⠈⠳⡀⠀⠘⢎⢧⠀⠀⡔⠁⠀⠀⠀⢀⡞⠁
⠀⠀⠀⠀⠙⠿⣦⣄⠀⠠⠉⠉⣹⣄⡹⢷⣀⡈⡹⠋⠀⡜⠁⠀⠀⠃⠀⠀⢰⡏⢧⠀⣠⠴⣳⢀⢴⣾⣫⡇⢸⠁⠀⠀⠀⠀⡜⠁⡀
⠀⠀⠀⠀⠀⠀⠈⠛⢷⡖⠒⠋⠁⡎⠉⠓⠲⢤⠛⢶⣤⣷⠒⠢⠤⠿⠉⠁⣿⣿⣿⠉⠀⠀⠉⠁⢸⠀⠀⠹⡈⠀⠀⠀⣠⠞⠀⢠⠁
⠀⠀⠀⠀⠀⠀⠀⠀⠀⢿⡀⠀⣸⠀⠀⠀⠀⡏⠀⠀⠀⢸⠀⠀⠀⠀⠀⠀⢿⢹⢻⠀⠀⠀⠀⠀⢸⠀⠀⠀⠳⣀⣠⠖⠁⠀⢠⡏⠀
⠀⠀⠀⠀⠀⠀⠀⠀⠀⠈⢇⣰⠃⠀⠀⠀⣸⢀⡤⠒⠙⣺⣀⠀⠀⠀⠀⠀⢸⢸⢸⠀⠀⠀⠀⠀⠈⣧⡒⠒⠒⠮⣄⡀⠀⢸⡟⠀⠀
⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⢸⡇⠀⠀⠀⠀⣿⡁⠀⠀⢸⠊⠀⠑⢄⠀⠀⠀⣣⣼⣸⠀⠀⠀⠀⠀⡜⠙⢧⠀⠀⠀⢀⡟⠂⠀⣿⠀⠀
⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⣾⠀⠀⠀⠀⢸⠁⣹⠀⠀⣾⠀⠀⠀⢀⡗⠀⠀⢸⣦⣿⠀⠀⠀⠀⢰⠁⠀⠘⣆⠀⠀⣎⣀⠀⠀⡷⠀⠀
⠀⠀⠀⠀⠀⠀⠀⠀⠀⢰⡇⠀⠀⠀⢠⠃⢀⣇⡠⢾⢿⠀⢀⡴⠋⠀⠀⠀⢸⢸⢸⠀⠀⠀⠀⠸⣄⡀⠀⢹⠙⢶⡏⠉⠉⠑⠻⠖⠠
⠀⠀⠀⠀⠀⠀⠀⠀⠀⣿⠁⠀⠀⢠⡧⠚⠁⠀⣠⠃⠸⢤⠋⠀⠀⠀⠀⠀⢸⢸⠈⡀⠀⠀⠀⠀⠀⠉⢳⣸⠀⠀⠙⢦⠀⠀⢀⠴⠊
⠀⠀⠀⠀⠀⠀⠀⠀⣸⠇⠀⠀⢰⠯⠤⣄⣠⠞⠁⠀⠀⢸⡤⠂⠀⠀⠀⠀⢸⢸⡀⡇⠀⠀⠀⠀⠀⠀⠀⠙⡆⠀⣠⠤⠽⣦⣼⡀⠀
⠀⠀⠀⠀⠀⠀⠀⢠⠟⠀⠀⢀⣞⣀⠤⢺⠷⠒⠒⡄⢀⠏⠀⠀⠀⠀⠀⢀⡎⢻⣏⢹⡀⠀⠀⠀⠀⠀⠀⠀⢱⣰⣃⠀⠀⠀⠉⠓⠂
"#;

//                      ¡WARNING PRESERVE WHITESPACE!
pub const EMO_POP_TOP: &str = r#"
⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⣠⠶⣶⡀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀
⢠⠐⠦⣆⣄⡀⡠⣄⣴⣲⣢⢵⣞⠀⠀⣿⡇⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀
⠀⠣⡀⠀⣩⣟⡾⣿⣻⣿⣿⡿⢿⡿⣧⣼⡾⡡⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀
⠀⠀⠸⢯⣾⣇⢝⣏⣯⡿⡿⠟⡟⣏⢿⡾⡗⡿⠸⢤⡀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀
⠀⠀⠘⣿⣯⣿⣯⣟⡵⠋⠀⠀⠈⡿⢻⣩⣃⣿⡕⡄⢤⣹⡶⢤⡀⠀⠀⠀⠀⠀⠀
⠀⠀⢀⣿⣿⣏⣿⣷⡇⣴⣚⣉⣉⡉⣷⣟⣶⢿⡇⢱⣖⡋⡴⠚⢻⢶⠀⠀⠀⠀⠀
⠀⠀⠐⣿⣿⡇⡇⢿⡇⠈⠙⠾⠿⠁⣿⣾⣯⣸⡇⠈⠀⠳⠗⣖⠋⣼⢷⡄⠀⠀⠀
⠀⠀⠁⠙⣿⡹⡇⠈⠀⠀⠀⠀⠀⠀⣯⣽⣿⡫⣇⡄⠀⠀⠀⠀⠹⡟⠋⢀⡵⡄⠀
⠀⠀⠀⠀⠟⠈⢯⠀⢋⡷⠂⠀⠀⣟⡟⣯⣧⠋⠟⠀⠀⠀⠀⠀⠀⠀⠙⣏⣀⣀⣧
⠀⠀⠀⠀⠀⠀⠀⠈⠳⠤⠖⣞⠁⠀⢸⡵⠃⠀⢀⣠⣖⣶⠲⠶⠶⠖⠚⠻⠝⠛⡃
⠀⠀⠀⠀⠀⠀⠀⠀⡠⣤⣤⠧⣴⣦⣴⣠⡾⣯⣯⢯⡿⣏⣇⠀⠀⠀⠀⠀⠀⡀⠃
⠀⠀⠀⠀⠀⠀⣰⣿⠟⠉⠀⠀⣶⠀⠀⠀⠻⣟⠶⣾⣿⣯⣿⢿⣴⠤⠖⠉⠀⠀⠀
⠀⠀⠀⠀⠀⡞⠁⠁⠘⢻⢯⣭⣿⡒⠒⠀⠀⠀⠀⠙⠷⢒⠟⠁⠀⠀⠀⠀⠀⠀⠀
⠀⠀⠀⢠⠃⠀⠀⠀⠰⠗⠋⠉⠓⢓⣀⡀⠀⠀⡀⣠⠎⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀
⠀⠀⠀⣷⣀⣀⡡⠤⠾⠿⠯⠭⠭⠭⠭⢶⣯⡗⠁⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀
⠀⠀⠀⠉⠛⡇⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⡾⠇⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀
⠀⠀⠀⠀⠀⢸⠀⠀⠀⠀⠀⠀⠀⠀⠀⣸⡇⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀
"#;

/*

This is the middle section that we rendered
in specifically on the start page paragraph.

⠀⠀⠀⠀⠀⢸⠀⠀⠀⠀⠀⠀⠀⠀⠀⠻⡇⠀⠀⠀
*/

//                      ¡WARNING PRESERVE WHITESPACE!
pub const EMO_POP_BOTTOM: &str = r#"
⠀⠀⠀⠀⠀⢸⠀⠀⠀⠀⠀⠀⠀⠀⠀⠻⡇⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀
⠀⠀⠀⠀⠀⣴⣇⠀⢦⠀⠀⠀⠀⠀⠀⠀⢹⣤⡀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀
⠀⠀⠀⠀⡜⣿⡿⠀⠸⣄⠀⠀⠀⠀⠀⠀⠀⢿⠙⠦⣄⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀
⠀⠀⢰⡏⠛⣿⣿⠀⠀⠀⠀⠀⠀⠀⠀⠀⡀⠤⠓⠒⠐⠚⠳⢤⡀⠀⠀⠀⠀⠀⠀
⠀⡜⢉⠆⠀⣿⣇⡀⠠⠀⠔⠐⠛⠊⠈⠀⠀⠀⠀⠓⢄⡀⠀⠀⠈⠳⢄⡀⠀⠀⠀
⠀⠉⠻⢷⡧⠽⡏⠀⠀⠀⠀⠀⠀⠀⠰⡄⠀⠀⠀⠀⠀⠀⠈⠒⠀⢀⠖⠁⠀⠀⠀
⠀⠀⠀⠀⠀⣇⠀⠀⠀⠸⠁⠀⠀⠀⠀⠀⠹⡄⠀⠀⠀⠀⠀⠀⡴⠃⠀⠀⠀⠀⠀
⠀⠀⠀⣀⢉⠂⠀⠀⠀⠆⠀⠀⠀⠀⠀⠀⠀⠀⠣⡄⠀⠀⢀⡾⠁⠀⠀⠀⠀⠀⠀
⠀⠀⡠⢁⡏⠀⠀⢠⠏⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⣠⠤⠋⣴⠁⠀⠀⠀⠀⠀⠀⠀
⠀⣠⠃⡜⠀⠀⠀⠀⣀⣴⠦⣒⡤⡶⠒⠂⠂⠁⠁⠀⢰⡇⠀⠀⠀⠀⠀⠀⠀⠀⠀
⠸⠥⠴⠿⠷⣷⣟⠋⠁⠀⠀⢘⡌⠀⠀⠀⠀⠀⠀⠀⣾⠃⠀⠀⠀⠀⠀⠀⠀⠀⠀
⠀⠀⠀⠀⠀⠘⡇⠀⠀⠀⠀⢸⠃⠀⠀⠀⠀⠀⠀⠀⠰⠏⠀⠀⠀⠀⠀⠀⠀⠀⠀
⠀⠀⠀⠀⠀⠀⢸⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀
"#;

// HOT_GIRL pinned bottom-right of `area`, cropped top/left if too small.
pub fn render_bottom_right(frame: &mut Frame, area: Rect) {
    let lines: Vec<&str> = HOT_GIRL.lines().filter(|l| !l.is_empty()).collect();
    let art_height: u16 = lines.len() as u16;
    let art_width: u16 = lines.iter().map(|l| l.chars().count()).max().unwrap_or(0) as u16;

    let avail_height: u16 = area.height;
    let avail_width: u16 = area.width;

    let visible_lines: Vec<&str> = if art_height > avail_height {
        let skip: usize = (art_height - avail_height) as usize;
        lines.into_iter().skip(skip).collect()
    } else {
        lines
    };

    let cropped_height: u16 = visible_lines.len() as u16;
    let render_width: u16 = art_width.min(avail_width);

    let target: Rect = bottom_right_rect(render_width, cropped_height, area);

    let text: Text<'_> = Text::from(
        visible_lines
            .into_iter()
            .map(Line::from)
            .collect::<Vec<_>>(),
    );

    let bg: Paragraph<'_> = Paragraph::new(text)
        .style(Style::default().fg(Color::Rgb(255, 133, 200)))
        .alignment(Alignment::Right);

    frame.render_widget(bg, target);
}

// Widest line of FELIX_ARGYLE (columns to reserve).
pub fn felix_art_width() -> u16 {
    FELIX_ARGYLE
        .lines()
        .filter(|l| !l.is_empty())
        .map(|l| l.chars().count() as u16)
        .max()
        .unwrap_or(0)
}

// FELIX_ARGYLE pinned bottom-right; same crop logic as `render_bottom_right`, own tint.
pub fn render_felix_bottom_right(frame: &mut Frame, area: Rect) {
    let lines: Vec<&str> = FELIX_ARGYLE.lines().filter(|l| !l.is_empty()).collect();
    let art_height: u16 = lines.len() as u16;
    let art_width: u16 = lines.iter().map(|l| l.chars().count()).max().unwrap_or(0) as u16;

    let avail_height: u16 = area.height;
    let avail_width: u16 = area.width;

    let visible_lines: Vec<&str> = if art_height > avail_height {
        let skip: usize = (art_height - avail_height) as usize;
        lines.into_iter().skip(skip).collect()
    } else {
        lines
    };

    let cropped_height: u16 = visible_lines.len() as u16;
    let render_width: u16 = art_width.min(avail_width);

    let target: Rect = bottom_right_rect(render_width, cropped_height, area);

    let text: Text<'_> = Text::from(
        visible_lines
            .into_iter()
            .map(Line::from)
            .collect::<Vec<_>>(),
    );

    let bg: Paragraph<'_> = Paragraph::new(text)
        .style(Style::default().fg(Color::Rgb(200, 160, 255)))
        .alignment(Alignment::Right);

    frame.render_widget(bg, target);
}

fn bottom_right_rect(width: u16, height: u16, area: Rect) -> Rect {
    let vertical = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Fill(1),
            Constraint::Length(height),
        ])
        .split(area);

    Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Fill(1),
            Constraint::Length(width),
        ])
        .split(vertical[1])[1]
}

/// ASTOLFO_TOP centered at the bottom of `area`, meeting the directions bar below it.
/// Too tall: crops rows off the top so the half touching the bar stays visible.
pub fn render_diva_top(frame: &mut Frame, area: Rect) {
    let lines: Vec<&str> = ASTOLFO_TOP.lines().filter(|l| !l.is_empty()).collect();
    let art_height: u16 = lines.len() as u16;
    let art_width: u16 = lines.iter().map(|l| l.chars().count()).max().unwrap_or(0) as u16;

    // Rows available.
    let avail_height: u16 = area.height;
    let avail_width: u16 = area.width;

    // Too tall: crop from the top so the bar-side half shows.
    let visible_lines: Vec<&str> = if art_height > avail_height {
        let skip: usize = (art_height - avail_height) as usize;
        lines.into_iter().skip(skip).collect()
    } else {
        lines
    };

    let cropped_height: u16 = visible_lines.len() as u16;
    let render_width: u16 = art_width.min(avail_width);

    let target:Rect = bottom_centered_rect(render_width, cropped_height, area);

    let text: Text<'_> = Text::from(
        visible_lines
            .into_iter()
            .map(Line::from)
            .collect::<Vec<_ >>(),
    );

    let bg: Paragraph<'_> = Paragraph::new(text)
        .style(Style::default().fg(Color::Rgb(90, 90, 100)))
        .alignment(Alignment::Center);

    frame.render_widget(bg, target);
}

/// ASTOLFO_BOTTOM centered at the top of `area`, continuing from the bar above it.
/// Too tall: crops rows off the bottom (the feet go first on short terminals).
pub fn render_diva_bottom(frame: &mut Frame, area: Rect) {
    let lines: Vec<&str> = ASTOLFO_BOTTOM.lines().filter(|l| !l.is_empty()).collect();
    let art_height: u16 = lines.len() as u16;
    let art_width: u16 = lines.iter().map(|l| l.chars().count()).max().unwrap_or(0) as u16;

    let avail_height: u16 = area.height;
    let avail_width: u16 = area.width;

    let visible_lines: Vec<&str> = if art_height > avail_height {
        lines.into_iter().take(avail_height as usize).collect()
    } else {
        lines
    };

    let cropped_height: u16 = visible_lines.len() as u16;
    let render_width: u16 = art_width.min(avail_width);

    let target: Rect = top_centered_rect(render_width, cropped_height, area);

    let text: Text<'_> = Text::from(
        visible_lines
            .into_iter()
            .map(Line::from)
            .collect::<Vec<_>>(),
    );

    let bg: Paragraph<'_> = Paragraph::new(text)
        .style(Style::default().fg(Color::Rgb(90, 90, 100)))
        .alignment(Alignment::Center);

    frame.render_widget(bg, target);
}

#[expect(unused)]
pub fn render_emo_pop_top(frame: &mut Frame, area: Rect) {
    let lines: Vec<&str> = EMO_POP_TOP.lines().filter(|l| !l.is_empty()).collect();
    let art_height: u16 = lines.len() as u16;
    let art_width: u16 = lines.iter().map(|l| l.chars().count()).max().unwrap_or(0) as u16;

    let avail_height: u16 = area.height;
    let avail_width: u16 = area.width;

    let visible_lines: Vec<&str> = if art_height > avail_height {
        let skip: usize = (art_height - avail_height) as usize;
        lines.into_iter().skip(skip).collect()
    } else {
        lines
    };

    let cropped_height: u16 = visible_lines.len() as u16;
    let render_width: u16 = art_width.min(avail_width);

    let target:Rect = centered_rect(render_width, cropped_height, area);

    let text: Text<'_> = Text::from(
        visible_lines
            .into_iter()
            .map(Line::from)
            .collect::<Vec<_ >>(),
    );

    let bg: Paragraph<'_> = Paragraph::new(text)
        .style(Style::default().fg(Color::Rgb(90, 90, 100)))
        .alignment(Alignment::Center);

    frame.render_widget(bg, target);
}

#[expect(unused)]
pub fn render_emo_pop_bottom(frame: &mut Frame, area: Rect) {
    let lines: Vec<&str> = EMO_POP_BOTTOM.lines().filter(|l| !l.is_empty()).collect();
    let art_height: u16 = lines.len() as u16;
    let art_width: u16 = lines.iter().map(|l| l.chars().count()).max().unwrap_or(0) as u16;

    let avail_height: u16 = area.height;
    let avail_width: u16 = area.width;

    let visible_lines: Vec<&str> = if art_height > avail_height {
        let skip: usize = (art_height - avail_height) as usize;
        lines.into_iter().skip(skip).collect()
    } else {
        lines
    };

    let cropped_height: u16 = visible_lines.len() as u16;
    let render_width: u16 = art_width.min(avail_width);

    let target: Rect = centered_rect(render_width, cropped_height, area);

    let text: Text<'_> = Text::from(
        visible_lines
            .into_iter()
            .map(Line::from)
            .collect::<Vec<_>>(),
    );

    let bg: Paragraph<'_> = Paragraph::new(text)
        .style(Style::default().fg(Color::Rgb(90, 90, 100)))
        .alignment(Alignment::Center);

    frame.render_widget(bg, target);
}

/// EMO_POP pinned bottom-right as one piece. The art is stored as two halves (the start screen
/// splits them around a paragraph, see `EMO_POP_BOTTOM`); here they are chained back together.
/// Same crop logic as `render_bottom_right`, own tint.
pub fn render_emo_pop_bottom_right(frame: &mut Frame, area: Rect) {
    let lines: Vec<&str> = EMO_POP_TOP
        .lines()
        .chain(EMO_POP_BOTTOM.lines())
        .filter(|l| !l.is_empty())
        .collect();
    let art_height: u16 = lines.len() as u16;
    let art_width: u16 = lines.iter().map(|l| l.chars().count()).max().unwrap_or(0) as u16;

    let avail_height: u16 = area.height;
    let avail_width: u16 = area.width;

    let visible_lines: Vec<&str> = if art_height > avail_height {
        let skip: usize = (art_height - avail_height) as usize;
        lines.into_iter().skip(skip).collect()
    } else {
        lines
    };

    let cropped_height: u16 = visible_lines.len() as u16;
    let render_width: u16 = art_width.min(avail_width);

    let target: Rect = bottom_right_rect(render_width, cropped_height, area);

    let text: Text<'_> = Text::from(
        visible_lines
            .into_iter()
            .map(Line::from)
            .collect::<Vec<_>>(),
    );

    let bg: Paragraph<'_> = Paragraph::new(text)
        .style(Style::default().fg(Color::Rgb(170, 150, 210)))
        .alignment(Alignment::Right);

    frame.render_widget(bg, target);
}

fn bottom_centered_rect(width: u16, height: u16, area: Rect) -> Rect {
    let vertical = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Fill(1),
            Constraint::Length(height),
        ])
        .split(area);

    Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Fill(1),
            Constraint::Length(width),
            Constraint::Fill(1),
        ])
        .split(vertical[1])[1]
}

fn top_centered_rect(width: u16, height: u16, area: Rect) -> Rect {
    let vertical = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(height),
            Constraint::Fill(1),
        ])
        .split(area);

    Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Fill(1),
            Constraint::Length(width),
            Constraint::Fill(1),
        ])
        .split(vertical[0])[1]
}

fn centered_rect(width: u16, height: u16, area: Rect) -> Rect {
    let vertical = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Fill(1),
            Constraint::Length(height),
            Constraint::Fill(1),
        ])
        .split(area);

    Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Fill(1),
            Constraint::Length(width),
            Constraint::Fill(1),
        ])
        .split(vertical[1])[1]
    }
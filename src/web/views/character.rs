use super::{card, form};
use crate::service::character::{level_of, train_cost, Character, JOB_LEVEL, SKILLS};

pub fn section(c: &Character) -> String {
    let Some(gender) = &c.gender else {
        return card("🧬 جنسیت خود را انتخاب کنید (فقط یک بار)", &form("/gender",
            r#"<button name="gender" value="male">مرد: تحمل بار بیشتر</button>
<button name="gender" value="female">زن: دقت و تاب‌آوری</button>"#));
    };
    let gender = if gender == "male" { "مرد" } else { "زن" };
    let job = SKILLS.iter().find(|s| c.job.as_deref() == Some(s.0)).map_or("ندارید", |s| s.2);
    let mut body = format!("<p>{gender} | شغل: {job}</p>");
    for (id, name, title) in SKILLS {
        let level = level_of(c, id);
        let button = form("/train", &format!(
            r#"<button name="skill" value="{id}">تمرین ({:.0}⚡)</button>"#, train_cost(c, id)));
        body += &format!(r#"<div class="row"><span>{name}: {level}</span>{button}</div>
<progress max="{JOB_LEVEL}" value="{level}"></progress>"#);
        let declined = c.declined.split(',').any(|d| d == id);
        if c.job.is_none() && level >= JOB_LEVEL && !declined {
            body += &form("/job", &format!(r#"<input type="hidden" name="skill" value="{id}">
<p>پیشنهاد شغل {title}</p><button name="accept" value="true">قبول</button>
<button name="accept" value="false">رد</button>"#));
        }
    }
    card("🎓 مهارت‌ها", &body)
}

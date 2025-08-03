diesel::table! {
    kc102_template_script (id) {
        id -> BigInt,
        template_id -> VarChar,
        script_id -> VarChar,
        create_time -> Datetime,
        update_time -> Datetime,
        delete_time -> Nullable<Datetime>
    }
}
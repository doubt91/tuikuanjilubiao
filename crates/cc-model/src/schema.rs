diesel::table! {
    users (id) {
        id -> Bigint,
        username -> Varchar,
        password -> Char,
        created_at -> Datetime,
        deleted_at -> Nullable<Datetime>,
    }
}

diesel::table! {
    payment_refund (id) {
        id -> Bigint,
        order_id -> Bigint,
        refund_no -> Varchar,
        amount -> Integer,
        status -> Varchar,
        reason -> Nullable<Varchar>,
        channel_refund_no -> Nullable<Varchar>,
        created_at -> Datetime,
        completed_at -> Nullable<Datetime>,
    }
}


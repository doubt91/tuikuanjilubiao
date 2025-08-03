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

diesel::table! {
    payment_refund_info (id) {
        id -> Bigint,
        refund_id -> Bigint,
        user_id -> Bigint,
        order_amount -> Integer,
        refund_fee -> Integer,
        actual_refund_amount -> Integer,
        payment_method -> Varchar,
        refund_channel -> Varchar,
        operator_id -> Nullable<Bigint>,
        remark -> Nullable<Varchar>,
        created_at -> Datetime,
        updated_at -> Datetime,
    }
}
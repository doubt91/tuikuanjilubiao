-- 创建退款记录表
CREATE TABLE IF NOT EXISTS payment_refund (
    id BIGINT AUTO_INCREMENT PRIMARY KEY,
    order_id BIGINT NOT NULL COMMENT '关联的订单ID',
    refund_no VARCHAR(64) UNIQUE NOT NULL COMMENT '退款单号',
    amount INT NOT NULL COMMENT '退款金额（分）',
    status VARCHAR(20) DEFAULT 'pending' COMMENT '退款状态：pending, processing, success, failed, delete',
    reason VARCHAR(255) NULL COMMENT '退款原因',
    channel_refund_no VARCHAR(64) NULL COMMENT '第三方渠道的退款单号',
    created_at DATETIME DEFAULT CURRENT_TIMESTAMP COMMENT '退款申请时间',
    completed_at DATETIME NULL COMMENT '退款完成时间'
);

-- 创建索引
CREATE INDEX idx_payment_refund_order_id ON payment_refund(order_id);
CREATE INDEX idx_payment_refund_status ON payment_refund(status);
CREATE INDEX idx_payment_refund_created_at ON payment_refund(created_at); 
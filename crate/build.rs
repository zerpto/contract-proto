//! Generates the gRPC code from `../proto`. Needs `protoc` on the PATH
//! (`brew install protobuf`). Server and client code are both generated: the
//! owning service uses the server, everyone else the client.
//!
//! `prost` writes one file per package, so only the files of the enabled
//! features are compiled. `common` is always compiled.

/// Cargo feature name and the proto files it enables. Add a row per service.
const SERVICES: &[(&str, &[&str])] = &[
    (
        "ACCOUNTING",
        &[
            "../proto/zerpto/accounting/v1/accounts.proto",
            "../proto/zerpto/accounting/v1/cash_accounts.proto",
            "../proto/zerpto/accounting/v1/credit_cards.proto",
            "../proto/zerpto/accounting/v1/journal_entries.proto",
            "../proto/zerpto/accounting/v1/periods.proto",
        ],
    ),
    (
        "BILLING",
        &["../proto/zerpto/billing/v1/entitlements.proto"],
    ),
    (
        "FULFILLMENT",
        &[
            "../proto/zerpto/fulfillment/v1/deliveries.proto",
            "../proto/zerpto/fulfillment/v1/goods_receipts.proto",
        ],
    ),
    ("HEALTH", &["../proto/zerpto/health/v1/health.proto"]),
    (
        "IAM",
        &[
            "../proto/zerpto/iam/v1/approvals.proto",
            "../proto/zerpto/iam/v1/authorization.proto",
            "../proto/zerpto/iam/v1/phone_verifications.proto",
            "../proto/zerpto/iam/v1/seats.proto",
            "../proto/zerpto/iam/v1/tenants.proto",
            "../proto/zerpto/iam/v1/users.proto",
        ],
    ),
    (
        "INVENTORY",
        &[
            "../proto/zerpto/inventory/v1/items.proto",
            "../proto/zerpto/inventory/v1/stock.proto",
            "../proto/zerpto/inventory/v1/stock_postings.proto",
            "../proto/zerpto/inventory/v1/warehouses.proto",
        ],
    ),
    (
        "INVOICING",
        &[
            "../proto/zerpto/invoicing/v1/customer_invoices.proto",
            "../proto/zerpto/invoicing/v1/open_documents.proto",
            "../proto/zerpto/invoicing/v1/vendor_bills.proto",
        ],
    ),
    (
        "ORDER",
        &[
            "../proto/zerpto/order/v1/purchase_orders.proto",
            "../proto/zerpto/order/v1/purchasing_settings.proto",
            "../proto/zerpto/order/v1/sales_orders.proto",
        ],
    ),
    (
        "PARTNER",
        &[
            "../proto/zerpto/partner/v1/customers.proto",
            "../proto/zerpto/partner/v1/vendors.proto",
        ],
    ),
    (
        "PAYMENT",
        &["../proto/zerpto/payment/v1/vendor_payments.proto"],
    ),
    // Cargo turns the `-` of `reference-data` into `_` in the env var name.
    (
        "REFERENCE_DATA",
        &["../proto/zerpto/referencedata/v1/regions.proto"],
    ),
    (
        "RELAY",
        &[
            "../proto/zerpto/relay/v1/file_storage.proto",
            "../proto/zerpto/relay/v1/payment_gateway.proto",
        ],
    ),
    ("TAX", &["../proto/zerpto/tax/v1/tax_rates.proto"]),
];

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("cargo:rerun-if-changed=../proto");

    let mut protos: Vec<&str> = vec!["../proto/zerpto/common/v1/common.proto"];
    for (feature, files) in SERVICES {
        // Cargo sets `CARGO_FEATURE_<NAME>` (upper case) for each enabled feature.
        if std::env::var_os(format!("CARGO_FEATURE_{feature}")).is_some() {
            protos.extend_from_slice(files);
        }
    }

    tonic_prost_build::configure().compile_protos(&protos, &["../proto"])?;
    Ok(())
}

# Zerpto Proto

The gRPC contracts between Zerpto services, and the Rust crate `zerpto-proto` generated from them. REST for browsers
and third parties is in `com.zerpto.openapi`. Rules for changing a contract are in [AGENTS.md](AGENTS.md).

## Layout

```
proto/zerpto/
  common/v1/common.proto               shared types (postal address)
  accounting/v1/accounts.proto         chart of accounts lookups, owned by accounting
  accounting/v1/cash_accounts.proto    cash account lookups, owned by accounting
  accounting/v1/credit_cards.proto     credit card limit and balance lookups, owned by accounting
  accounting/v1/journal_entries.proto  posting and reversing documents' journal entries, owned by accounting
  accounting/v1/periods.proto          whether a date can be posted to, owned by accounting
  billing/v1/entitlements.proto        tenant entitlements and feature catalogue, owned by billing
  fulfillment/v1/deliveries.proto      sales delivery and delivery line reads, owned by fulfillment
  fulfillment/v1/goods_receipts.proto  goods receipt line reads, owned by fulfillment
  health/v1/health.proto               liveness probe
  iam/v1/approvals.proto               does a document need approval, owned by the IAM service
  iam/v1/authorization.proto           authorization checks, owned by the IAM service
  iam/v1/phone_verifications.proto     phone verified flag and phone hash, owned by the IAM service
  iam/v1/seats.proto                   seats in use per tenant, owned by the IAM service
  iam/v1/tenants.proto                 tenant settings, owned by the IAM service
  iam/v1/users.proto                   user names by id, owned by the IAM service
  inventory/v1/items.proto             item lookups, owned by inventory
  inventory/v1/stock.proto             quantity on hand, owned by inventory
  inventory/v1/stock_postings.proto    stock movements of other services' documents, owned by inventory
  inventory/v1/warehouses.proto        warehouse lookups, owned by inventory
  invoicing/v1/customer_invoices.proto customer invoice and balance reads (AR), owned by invoicing
  invoicing/v1/open_documents.proto    open invoice and bill counts, owned by invoicing
  invoicing/v1/vendor_bills.proto      vendor bill reads (AP), owned by invoicing
  order/v1/purchase_orders.proto       purchase order reads, owned by order
  order/v1/purchasing_settings.proto   purchasing tolerances and accounts, owned by order
  order/v1/sales_orders.proto          sales order reads, owned by order
  partner/v1/customers.proto           customer lookups, owned by partner
  partner/v1/vendors.proto             vendor lookups, owned by partner
  payment/v1/vendor_payments.proto     applying vendor down payments to bills, owned by payment
  referencedata/v1/regions.proto       region tree and address checks, owned by reference-data
  relay/v1/file_storage.proto          storing, linking to and deleting files, owned by relay
  relay/v1/payment_gateway.proto       payment pages and refunds, owned by relay
  tax/v1/tax_rates.proto               tax and withholding rate names, owned by tax
crate/                                 the zerpto-proto crate (build.rs + src/lib.rs)
buf.yaml                               lint and breaking-change rules
```

Each service owns `proto/zerpto/<service>/v1/`. The package is `zerpto.<service>.v1`.

| Package | Feature | Owner (serves it) | Clients |
| --- | --- | --- | --- |
| `zerpto.accounting.v1` | `accounting` | accounting (not served yet) | order, fulfillment, invoicing, payment |
| `zerpto.billing.v1` | `billing` | billing | IAM (enterprise only; community IAM does not call it) |
| `zerpto.fulfillment.v1` | `fulfillment` | fulfillment (not served yet) | invoicing |
| `zerpto.health.v1` | `health` | every service | any |
| `zerpto.iam.v1` | `iam` | IAM | every service |
| `zerpto.inventory.v1` | `inventory` | inventory (not served yet) | order, fulfillment, invoicing |
| `zerpto.invoicing.v1` | `invoicing` | invoicing (not served yet) | partner, payment, order |
| `zerpto.order.v1` | `order` | order (not served yet) | fulfillment, invoicing, payment |
| `zerpto.partner.v1` | `partner` | partner (not served yet) | order, fulfillment, invoicing, payment, quotation, accounting |
| `zerpto.payment.v1` | `payment` | payment (not served yet) | invoicing |
| `zerpto.referencedata.v1` | `reference-data` | reference-data | IAM; warehouses and partners later |
| `zerpto.relay.v1` | `relay` | relay | billing, partner |
| `zerpto.tax.v1` | `tax` | tax (no service project yet) | partner |

`zerpto.common.v1` has no feature: it is always compiled.

Events are not defined here. They travel as JSON over NATS through the shared outbox of `zerpto-core`. Event contracts live in the sibling project `contract.event` (see [../contract.event/README.md](../contract.event/README.md)).

## Use it from a Rust service

Needs `protoc` on the PATH (`brew install protobuf`). Pick the features you need; none are on by default.

```toml
[workspace.dependencies]
zerpto-proto = { git = "<repo url>", tag = "v0.1.0", features = ["iam"] }
```

Then in the service's `Cargo.toml`: `zerpto-proto = { workspace = true }`. Update by bumping `tag`.

Call a service (a client):

```rust
use zerpto_proto::iam::v1::{authorization_client::AuthorizationClient, AuthorizeRequest, Decision};

let mut client = AuthorizationClient::connect("http://iam:50051").await?;
let reply = client
    .authorize(AuthorizeRequest {
        user_id: user_id.to_string(),
        tenant_id: tenant_id.to_string(),
        permission_keys: vec!["expenses.read".into()],
    })
    .await?
    .into_inner();
if reply.decision() != Decision::Allowed {
    // deny
}
```

Serve a service (the owner):

```rust
use zerpto_proto::iam::v1::{
    authorization_server::{Authorization, AuthorizationServer},
    AuthorizeRequest, AuthorizeResponse,
};
use tonic::{Request, Response, Status};

struct Authz;

#[tonic::async_trait]
impl Authorization for Authz {
    async fn authorize(&self, req: Request<AuthorizeRequest>) -> Result<Response<AuthorizeResponse>, Status> {
        // ...
        todo!()
    }
}

tonic::transport::Server::builder()
    .add_service(AuthorizationServer::new(Authz))
    .serve(addr)
    .await?;
```

## Check it

```sh
buf lint
buf breaking --against '.git#tag=<last>'
cargo build --all-features
cargo build --no-default-features --features iam
```

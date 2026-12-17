# Changelog

## Unreleased (next tag: v0.1.3)

Additive on the wire.

- `zerpto.order.v1`, new file `purchasing_settings.proto`. Owned by the order service. `PurchasingSettings.GetPurchasingSettings(tenant_id)`
  answers `settings { quantity_tolerance_percent, price_tolerance_percent, grni_account_id?, variance_account_id?,
  vendor_advance_account_id? }`. Percentages are decimal strings with two decimals; a tenant with no saved settings gets
  the defaults ("0.00", no account). Invoicing is the first client (vendor bill match and posting). Same fields as
  `PurchasingSettings` in the REST contract.
- `zerpto.iam.v1`. `Approvals.BatchGetApprovalsByDocument(tenant_id, document_type, document_ids[])` answers the latest
  approval request per document (`approval_id`, `status`, `requested_by`, `requested_at`, `decided_by?`, `decided_at?`),
  at most 100 ids. Order is the first client (purchase order "requested by / approved by"). New enum `ApprovalStatus`.
- `zerpto.inventory.v1`. `Warehouses.BatchGetWarehouses(tenant_id, warehouse_ids[])` answers `warehouses[]` (the
  existing `Warehouse` message), at most 100 ids, unknown ids left out. Order and fulfillment name the warehouse of a
  page of documents with it.
- `zerpto.accounting.v1`. `CashAccount` gains `name` (6), `bank_name` (7, optional) and `account_number` (8,
  optional); `CreditCard` gains `name` (8). Payment shows "paid from" with them. Older servers leave them empty or absent.
- `zerpto.partner.v1`. `Vendor.credit_limit` (new field 12, `optional string`): the vendor's credit limit as a decimal
  string, absent when none is set. Same meaning as `Customer.credit_limit`.
- `zerpto.fulfillment.v1`. Owned by fulfillment; invoicing is the client.
  - `GoodsReceipts.ListPostedGoodsReceiptLines`: posted receipt lines of one vendor, paged. `GoodsReceiptLineRef` gains
    `vendor_id` (9) and `goods_receipt_number` (10). Fulfillment does not report billed quantities; invoicing subtracts
    its own.
  - `Deliveries.GetDelivery`: one delivery by id with its lines (new messages `Delivery`, `GetDeliveryRequest`,
    `GetDeliveryResponse`).
- `zerpto.iam.v1`, new file `users.proto`. Owned by the IAM service. `Users.BatchGetUsers(tenant_id, user_ids[])`
  answers `users[{ user_id, name, email, status }]` and `not_found_ids[]`, at most 100 ids, scoped by tenant. Partner
  is the first client (`salesperson_name`, `created_by`, `updated_by` names).
- `zerpto.accounting.v1`. `Account` (answer of the existing `Accounts.BatchGetAccounts`) gains `code` (3) and `name`
  (4); older servers leave them empty. Partner names a vendor's default expense and payable accounts with them.
- `zerpto.tax.v1`, new feature `tax` (also in `all`), new file `tax_rates.proto`. Owned by the tax service (no service
  project yet). `TaxRates.BatchGetTaxRates(tenant_id, tax_rate_ids[])` answers `tax_rates[{ tax_rate_id, name, rate }]`
  (`rate` a decimal string, percent) and `not_found_ids[]`, at most 100 ids. Partner names a vendor's withholding rate.
- `zerpto.fulfillment.v1`. `GoodsReceiptLineRef` gains `vendor_id` (field 9, plain UUID of the receipt's vendor) and
  `goods_receipt_number` (field 10). Both are always set by a server that has the tag; a server on the previous tag
  leaves them empty, so a client must treat an empty `vendor_id` as "not answered" and fall back to the purchase
  order's vendor.

Also in this tag. Additive on the wire; no service has to change until it bumps the tag. After a bump, servers of a service that gained
rpcs implement them, and code that builds a message that gained fields sets them. Invoicing (customer invoices and
vendor bills) is the new client of `accounting`, `partner`, `inventory`, `order`, `fulfillment`, `payment` and `iam`.
Journal posting is synchronous: a refused posting fails the invoice's confirm or void.

- `zerpto.iam.v1`, new file `approvals.proto`. Owned by the IAM service. Services that ask for approvals (order first)
  are clients.
  - `Approvals.RequestApproval`. Asks whether a purchase order, AP invoice or AP payment needs approval under the
    tenant's approval rules. Answers `OUTCOME_NOT_REQUIRED` or `OUTCOME_PENDING` with an `approval_id`.
  - Idempotent per tenant, document type and document id. Ids are plain lowercase UUIDs, `amount` is a decimal string.
  - The document types match the REST approval rules (`purchase_order`, `ap_invoice`, `ap_payment`).

- `zerpto.accounting.v1`. Owned by the accounting service.
  - `Accounts.GetControlAccounts` (`accounts.proto`). The account that fills a fixed role (Accounts Receivable,
    Accounts Payable, Vendor Advances) and whether it accepts postings, so callers never hard-code chart codes.
  - `JournalEntries.PostJournalEntry` and `JournalEntries.ReverseJournalEntry`, new file `journal_entries.proto`.
    Books and reverses the entry of a source document. Idempotent per tenant, source type and source id; a refusal
    (closed period, unknown or non-postable account, currency) is an outcome, and books nothing.
- `zerpto.partner.v1`. `GetCustomerResponse.customer` (new field 2, the `Customer` message of v0.1.2): the customer's
  details, including `payment_terms_days`. Older servers leave it absent.
- `zerpto.order.v1`. `PurchaseOrderLineRef` gains `unit_price` (9), `account_id` (10) and `description` (11), for
  three-way matching of bills and the account fallback of bill lines.
- `zerpto.iam.v1`. `GetTenantResponse.timezone` (new field 3): the tenant's IANA timezone, to find the tenant's today.
- `zerpto.fulfillment.v1`, new feature `fulfillment` (also in `all`). Owned by the fulfillment service.
  - `GoodsReceipts.BatchGetGoodsReceiptLines` (`goods_receipts.proto`). Receipt lines with their receipt's status,
    purchase order line and received quantity.
  - `Deliveries.ListPostedDeliveryLines` (new file `deliveries.proto`). The delivery lines of one sales order with
    their delivery's number, date and status, sales order line, item and delivered quantity, so invoicing can make a
    draft AR invoice from a sales order's posted deliveries (`POST /v1/sales/orders/{id}/invoice`). Without
    `delivery_ids` it answers every posted delivery of the order; with them it answers exactly those deliveries
    whatever their status (an unknown id, or a delivery of another order, is left out), so the caller can tell
    `unknown_delivery` from `delivery_not_posted`. Which deliveries are invoiced stays invoicing's record.
- `zerpto.order.v1`. `SalesOrder` gains `customer_id` (4), `currency` (5) and `number` (6); `SalesOrderLine` gains
  `description` (4), `unit_price` (5) and `account_id` (6), so an invoice made from a sales order's deliveries copies
  the order's customer, currency and line prices (`SalesOrders.GetSalesOrder`). The order stores no tax rate and no
  discount on a line, so none is sent.
- `zerpto.payment.v1`, new feature `payment` (also in `all`). Owned by the payment service.
  - `VendorPayments.ApplyDownPayments` (`vendor_payments.proto`). Applies a vendor's down payments on a bill's
    purchase orders when the bill is posted. Idempotent per tenant and bill; returns the amount applied.

Payment (customer and vendor payments) is the client of the reads below, and of `partner` (`GetCustomer`,
`GetVendor`), `order` (`BatchGetPurchaseOrders`), `accounting` (`GetPeriodForDate`, `GetControlAccounts`,
`PostJournalEntry`, `ReverseJournalEntry`) and `iam` (`GetTenant`). It checks before it writes and books its own
journal entries; invoicing updates itself from payment's events.

- `zerpto.invoicing.v1`, beside the `OpenDocuments` of v0.1.2. Owned by the invoicing service.
  - `CustomerInvoices.BatchGetCustomerInvoices` (`customer_invoices.proto`). Per invoice: customer, status, currency,
    `total` and `amount_due` (decimal strings, two decimals) and number. An unknown id is left out.
  - `VendorBills.BatchGetVendorBills` (`vendor_bills.proto`). The same for vendor bills, with the vendor.
- `zerpto.accounting.v1`. Owned by the accounting service.
  - `CashAccounts.BatchGetCashAccounts`, new file `cash_accounts.proto`. Status (active, archived), currency, ledger
    account and whether that ledger account accepts postings.
  - `CreditCards.BatchGetCreditCards`, new file `credit_cards.proto`. Status, currency, liability ledger account and
    whether it accepts postings, `credit_limit` (absent when none is tracked) and the current `balance` owed.
  - `ControlAccountRole.CONTROL_ACCOUNT_ROLE_UNEARNED_REVENUE` (4): Unearned Revenue (2-1600), where a customer
    payment's unapplied part is held.
  - `JournalSourceType.JOURNAL_SOURCE_TYPE_AR_PAYMENT` (4): a customer payment, booked when recorded (Dr cash
    account's ledger account; Cr Accounts Receivable for the allocated part, Cr Unearned Revenue for the rest).
  - `JournalSourceType.JOURNAL_SOURCE_TYPE_AP_PAYMENT` (5): a vendor payment, booked when confirmed (Dr Vendor
    Advances; Cr the cash account's ledger account or the credit card's liability account). Each allocation books its
    own `JOURNAL_SOURCE_TYPE_AP_PAYMENT_ALLOCATION` entry; a void reverses all of them.

Credit limit check and file storage:

- `zerpto.partner.v1`. `Customer.credit_limit` (new field 12, optional): the customer's credit limit, a decimal string
  with two decimals in the tenant's base currency; absent means no limit. Returned by `Customers.GetCustomer`. Order
  reads it before it confirms a sales order.
- `zerpto.invoicing.v1`. `CustomerInvoices.GetCustomerBalance`: unpaid posted invoices, unapplied credit notes and down
  payments, and the first less the second. Owned by invoicing; order is a new client.
- `zerpto.relay.v1`, new file `file_storage.proto`. Owned by relay; partner is the client.
  - `Files.StoreFile` (client streaming, idempotent on the requesting service and its reference),
    `Files.GetFileDownloadUrl` (15 minute link) and `Files.DeleteFile`. Relay does not check record permissions; the
    calling service does.

## v0.1.2

Additive; no service has to change. Partner serves the new rpcs, invoicing serves the new package.

- `zerpto.invoicing.v1`, new feature `invoicing` (also in `all`). Owned by the invoicing service; partner is the client.
  - `OpenDocuments.CountOpenInvoices` (`open_documents.proto`). Draft and unpaid AR invoices of one customer.
  - `OpenDocuments.CountOpenBills`. Draft and unpaid AP bills of one vendor.
  - Partner uses them to refuse archiving (`customer_has_open_invoices`, `vendor_has_open_bills`).
- `zerpto.partner.v1`. Existing rpcs and fields are unchanged.
  - `Customers.BatchGetCustomers` and the new `Customer` message (details, status, address).
  - `Vendors.BatchGetVendors`, and `Vendor.status` (field 11).
  - Batches take at most 100 ids; unknown ids come back in `not_found_ids`.

## v0.1.1

Additive; no service has to change. Billing is the client of the new package and relay serves it.

- `zerpto.relay.v1`, new feature `relay` (also in `all`). Owned by the relay service.
  - `PaymentGatewayService.CreatePaymentPage` (`payment_gateway.proto`). Opens a hosted payment page.
  - `PaymentGatewayService.CreateRefund`. Sends part or all of a payment back.
  - Both are idempotent on the requesting service and its reference. The status codes are written in the proto.
- The outcomes are the NATS events `zerpto.relay.payment-page.updated` and `zerpto.relay.refund.updated`. They are
  JSON, so they are not defined here.

## v0.1.0

First release. `health` and `authorization` moved here from `zerpto-core`. `health` is unchanged on the wire. The
identity package was renamed to `iam`, so its gRPC path changes (see below).

### Packages

- `zerpto.health.v1` (`Health.Check`), feature `health`.
- `zerpto.iam.v1`, feature `iam`. Owned by the IAM service.
  - `Authorization.Authorize`. It was `zerpto.identity.v1` in `zerpto-core`: the messages are the same, but the call
    path is now `/zerpto.iam.v1.Authorization/Authorize`, so the server and every client must move to this crate
    together.
  - `Tenants.GetTenant` (`tenants.proto`). The tenant's base currency.
  - `Seats.GetSeatsInUse` (`seats.proto`). Billing is the client. Returns the seats a tenant uses: active members (not
    deactivated) plus pending invitations not yet accepted. An unknown tenant answers 0.
  - `PhoneVerifications.GetPhoneVerification` (`phone_verifications.proto`). Billing is the client. Returns whether the
    user has a verified phone and a stable lowercase hex hash of the normalized number (empty when no phone; never the
    number itself), so billing can allow one free trial per phone. An unknown user answers `verified = false`.
- `zerpto.billing.v1` (`Entitlements.GetTenantEntitlements`, `Entitlements.GetTrialAvailability`,
  `Entitlements.ListFeatures`), feature `billing`. Owned by the billing service. Lets IAM ask a tenant's status,
  whether paid features are locked and its seat limit, whether a user can still start a trial, and read the feature
  catalogue (key, minimum plan, read or write). IAM applies the rules (owner check, seat count, permission filtering);
  billing never reads IAM data.
- `zerpto.referencedata.v1` (`Regions.ResolveAddress`), feature `reference-data`. Owned by the reference-data service.
  Lets a service (IAM first, later warehouses and partners) check an address against the region tree without repeating
  the depth rule. A bad address is an `Outcome`, not a gRPC error.
- `zerpto.partner.v1`, feature `partner`.
  - `Vendors.GetVendor`. Whether a tenant's vendor is active, archived or unknown. `GetVendorResponse` also carries the
    `Vendor`.
  - `Customers.GetCustomer`. The same status for a customer.
- `zerpto.inventory.v1`, feature `inventory`.
  - `Items.BatchGetItems`. Status, purchase and sales account and stocked flag of items. `Item` also carries the item's
    details (SKU, name, type, units, prices and so on).
  - `Stock.BatchGetStockOnHand`. The quantity of items on hand.
  - `Warehouses.GetWarehouse` (`warehouses.proto`). Whether a warehouse is active, archived or unknown, and its
    details.
  - `StockPostings.PostStockMovements` (`stock_postings.proto`). Applies the stock movements of a goods receipt or
    delivery once per source document, all or nothing, and returns the cost each was valued at.
- `zerpto.accounting.v1`, feature `accounting`.
  - `Accounts.BatchGetAccounts`. Whether accounts accept postings.
  - `Periods.GetPeriodForDate` (`periods.proto`). Whether a date's period is open or closed.
- `zerpto.order.v1` (`PurchaseOrders.BatchGetPurchaseOrderLines`, `PurchaseOrders.BatchGetPurchaseOrders`,
  `SalesOrders.GetSalesOrder`), feature `order`. What fulfillment needs to check receipts and deliveries, and to show a
  receipt's purchase orders.
- `zerpto.common.v1`: types shared by services, starting with `Address`. Always compiled.

The order and fulfillment services are the clients of `partner`, `inventory`, `accounting` and `order`. No server
implements those four packages yet.

### Crate

- Features: one per service package, plus `all` for every service. None is on by default.
- Depends on `prost-types`, which the generated code needs for `google.protobuf.Timestamp`.


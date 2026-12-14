# Company page traffic checks

Gate 2 stores one current observation per company page and check kind. The
`page_key` is the existing company platform key. The URL check uses the saved
page address. Counter evidence also requires the same counter ID. Action
evidence requires the same counter and primary goal IDs. Gate 3 reads these
observations for the launch page.

For `kind = 'url'`, `url_result` schema version 1 is the
`guru_domain::product_utm::ProductUtmCheck` response, including the input
address, the final address, the HTTP status, the query preservation result and
any check issues. The counter and action rows each record a manual confirmation
and its time. Existing matching Метрика control views are read at their source.
No result is copied across pages or into a product.

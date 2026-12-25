// CAT-21 😺 - START
use super::*;

#[test]
fn cat21_transaction_is_indexed_as_inscription() {
  let core = mockcore::spawn();
  core.mine_blocks(1);

  let ord = TestServer::spawn_with_args(&core, &["--index-cat21"]);

  // Broadcast a transaction with nLockTime=21
  let cat_txid = core.broadcast_tx(TransactionTemplate {
    inputs: &[(1, 0, 0, Witness::new())],
    lock_time: 21,
    ..default()
  });

  core.mine_blocks(1);

  let inscription_id = InscriptionId {
    txid: cat_txid,
    index: 0,
  };

  // The cat should appear as inscription #0
  ord.assert_response_regex(
    format!("/inscription/{inscription_id}"),
    ".*<h1>Cat 0</h1>.*",
  );
}

#[test]
fn non_cat21_transaction_is_not_indexed() {
  let core = mockcore::spawn();
  core.mine_blocks(1);

  let ord = TestServer::spawn_with_args(&core, &["--index-cat21"]);

  // Broadcast a normal transaction (nLockTime=0)
  let normal_txid = core.broadcast_tx(TransactionTemplate {
    inputs: &[(1, 0, 0, Witness::new())],
    ..default()
  });

  core.mine_blocks(1);

  let inscription_id = InscriptionId {
    txid: normal_txid,
    index: 0,
  };

  // Should return 404 — not indexed
  let response = ord.request(format!("/inscription/{inscription_id}"));
  assert_eq!(response.status(), StatusCode::NOT_FOUND);
}

#[test]
fn cat21_preview_returns_cat21_template() {
  let core = mockcore::spawn();
  core.mine_blocks(1);

  let ord = TestServer::spawn_with_args(&core, &["--index-cat21"]);

  let cat_txid = core.broadcast_tx(TransactionTemplate {
    inputs: &[(1, 0, 0, Witness::new())],
    lock_time: 21,
    ..default()
  });

  core.mine_blocks(1);

  let inscription_id = InscriptionId {
    txid: cat_txid,
    index: 0,
  };

  // Preview should contain the cat21 template with data attributes
  ord.assert_response_regex(
    format!("/preview/{inscription_id}"),
    format!(
      r".*data-txid={cat_txid}.*data-block-hash=[[:xdigit:]]{{64}}.*data-fee=\d+.*data-weight=\d+.*cat21\.js.*"
    ),
  );
}

#[test]
fn cat21_preview_has_correct_fee_and_weight() {
  let core = mockcore::spawn();
  core.mine_blocks(1);

  let cat_txid = core.broadcast_tx(TransactionTemplate {
    inputs: &[(1, 0, 0, Witness::new())],
    lock_time: 21,
    fee: 1234,
    ..default()
  });

  core.mine_blocks(1);

  let ord = TestServer::spawn_with_args(&core, &["--index-cat21"]);

  let inscription_id = InscriptionId {
    txid: cat_txid,
    index: 0,
  };

  // All data attributes should be present and correct
  ord.assert_response_regex(
    format!("/preview/{inscription_id}"),
    format!(
      r".*data-txid={cat_txid}.*data-block-hash=[[:xdigit:]]{{64}}.*data-fee=1234.*data-weight=\d+.*"
    ),
  );
}

#[test]
fn multiple_cat21_transactions_get_sequential_numbers() {
  let core = mockcore::spawn();
  core.mine_blocks(1);

  let ord = TestServer::spawn_with_args(&core, &["--index-cat21"]);

  // First cat
  let cat_txid_0 = core.broadcast_tx(TransactionTemplate {
    inputs: &[(1, 0, 0, Witness::new())],
    lock_time: 21,
    ..default()
  });
  core.mine_blocks(1);

  // Second cat (need another UTXO)
  core.mine_blocks(1);
  let cat_txid_1 = core.broadcast_tx(TransactionTemplate {
    inputs: &[(3, 0, 0, Witness::new())],
    lock_time: 21,
    ..default()
  });
  core.mine_blocks(1);

  let id_0 = InscriptionId {
    txid: cat_txid_0,
    index: 0,
  };
  let id_1 = InscriptionId {
    txid: cat_txid_1,
    index: 0,
  };

  // Cat #0 and Cat #1
  ord.assert_response_regex(format!("/inscription/{id_0}"), r".*<h1>Cat 0</h1>.*");
  ord.assert_response_regex(format!("/inscription/{id_1}"), r".*<h1>Cat 1</h1>.*");
}

#[test]
fn bonus_cat_on_an_already_catted_sat_gets_the_next_positive_number() {
  let core = mockcore::spawn();
  core.mine_blocks(1);

  let ord = TestServer::spawn_with_args(&core, &["--index-cat21"]);

  // Mint: the cat lands on the first sat of output 0.
  let mint_txid = core.broadcast_tx(TransactionTemplate {
    inputs: &[(1, 0, 0, Witness::new())],
    lock_time: 21,
    ..default()
  });
  core.mine_blocks(1);

  // Move it with nLockTime=21: the move mints a bonus cat onto the first sat
  // of its output 0, the sat the moved cat rides. Both cats share one sat,
  // and the chain is far below the regtest jubilee height.
  let move_txid = core.broadcast_tx(TransactionTemplate {
    inputs: &[(2, 1, 0, Witness::new())],
    lock_time: 21,
    ..default()
  });
  core.mine_blocks(1);

  let number = |txid: Txid| {
    let response = ord.json_request(format!("/inscription/{}", InscriptionId { txid, index: 0 }));
    assert_eq!(response.status(), StatusCode::OK);
    // The cat text layer renames the `reinscription` charm, so read the number
    // from the raw JSON rather than through `api::Inscription`.
    serde_json::from_str::<serde_json::Value>(&response.text().unwrap()).unwrap()["number"]
      .as_i64()
      .unwrap()
  };

  assert_eq!(number(mint_txid), 0);
  assert_eq!(number(move_txid), 1);
}

#[test]
fn cat21_inscription_page_shows_cat_heading_in_title() {
  let core = mockcore::spawn();
  core.mine_blocks(1);

  let ord = TestServer::spawn_with_args(&core, &["--index-cat21"]);

  let cat_txid = core.broadcast_tx(TransactionTemplate {
    inputs: &[(1, 0, 0, Witness::new())],
    lock_time: 21,
    ..default()
  });

  core.mine_blocks(1);

  let inscription_id = InscriptionId {
    txid: cat_txid,
    index: 0,
  };

  // The page title should say "Cat 0"
  ord.assert_response_regex(
    format!("/inscription/{inscription_id}"),
    r".*<title>Cat 0</title>.*",
  );
}

#[test]
fn cat21_json_api_returns_inscription() {
  let core = mockcore::spawn();
  core.mine_blocks(1);

  let ord = TestServer::spawn_with_args(&core, &["--index-cat21"]);

  let cat_txid = core.broadcast_tx(TransactionTemplate {
    inputs: &[(1, 0, 0, Witness::new())],
    lock_time: 21,
    ..default()
  });

  core.mine_blocks(1);

  let inscription_id = InscriptionId {
    txid: cat_txid,
    index: 0,
  };

  let response = ord.json_request(format!("/inscription/{inscription_id}"));
  assert_eq!(response.status(), StatusCode::OK);

  let json: api::Inscription = serde_json::from_str(&response.text().unwrap()).unwrap();
  assert_eq!(json.id, inscription_id);
  assert_eq!(json.number, 0);
  assert_eq!(json.content_type, None);
  assert_eq!(json.content_length, None);
}

#[test]
fn cat21_inscriptions_page_shows_cats_heading() {
  let core = mockcore::spawn();
  core.mine_blocks(1);

  let ord = TestServer::spawn_with_args(&core, &["--index-cat21"]);

  core.broadcast_tx(TransactionTemplate {
    inputs: &[(1, 0, 0, Witness::new())],
    lock_time: 21,
    ..default()
  });

  core.mine_blocks(1);

  ord.assert_response_regex("/inscriptions", r".*<h1>All Cats</h1>.*");
}

#[test]
fn cat21_content_returns_404() {
  let core = mockcore::spawn();
  core.mine_blocks(1);

  let ord = TestServer::spawn_with_args(&core, &["--index-cat21"]);

  let cat_txid = core.broadcast_tx(TransactionTemplate {
    inputs: &[(1, 0, 0, Witness::new())],
    lock_time: 21,
    ..default()
  });

  core.mine_blocks(1);

  let inscription_id = InscriptionId {
    txid: cat_txid,
    index: 0,
  };

  // Cats have no on-chain content — SVG is rendered client-side in preview
  let response = ord.request(format!("/content/{inscription_id}"));
  assert_eq!(response.status(), StatusCode::NOT_FOUND);
}

#[test]
fn cat21_inscription_page_has_traits_section() {
  let core = mockcore::spawn();
  core.mine_blocks(1);

  let ord = TestServer::spawn_with_args(&core, &["--index-cat21"]);

  let cat_txid = core.broadcast_tx(TransactionTemplate {
    inputs: &[(1, 0, 0, Witness::new())],
    lock_time: 21,
    fee: 5000,
    ..default()
  });

  core.mine_blocks(1);

  let inscription_id = InscriptionId {
    txid: cat_txid,
    index: 0,
  };

  // The inscription page should include the traits container with all data attributes
  ord.assert_response_regex(
    format!("/inscription/{inscription_id}"),
    format!(
      r#".*<div id="cat21-traits"\s+data-txid={cat_txid}\s+data-block-hash=[[:xdigit:]]{{64}}\s+data-fee=5000\s+data-weight=\d+>.*cat21-traits\.css.*cat21-traits\.js.*"#
    ),
  );
}
#[test]
fn cat_url_rewrites_to_inscription() {
  let core = mockcore::spawn();
  core.mine_blocks(1);

  let ord = TestServer::spawn_with_args(&core, &["--index-cat21"]);

  let cat_txid = core.broadcast_tx(TransactionTemplate {
    inputs: &[(1, 0, 0, Witness::new())],
    lock_time: 21,
    ..default()
  });

  core.mine_blocks(1);

  let inscription_id = InscriptionId {
    txid: cat_txid,
    index: 0,
  };

  // /cat/ URL should serve the same content as /inscription/
  ord.assert_response_regex(format!("/cat/{inscription_id}"), ".*<h1>Cat 0</h1>.*");
}

#[test]
fn cats_url_rewrites_to_inscriptions() {
  let core = mockcore::spawn();
  core.mine_blocks(1);

  let ord = TestServer::spawn_with_args(&core, &["--index-cat21"]);

  core.broadcast_tx(TransactionTemplate {
    inputs: &[(1, 0, 0, Witness::new())],
    lock_time: 21,
    ..default()
  });

  core.mine_blocks(1);

  // /cats URL should serve the same content as /inscriptions
  ord.assert_response_regex("/cats", r".*<h1>All Cats</h1>.*");
}

#[test]
fn cat21_json_tx_uses_cat_terminology() {
  let core = mockcore::spawn();
  core.mine_blocks(1);

  let ord = TestServer::spawn_with_args(&core, &["--index-cat21"]);

  let cat_txid = core.broadcast_tx(TransactionTemplate {
    inputs: &[(1, 0, 0, Witness::new())],
    lock_time: 21,
    ..default()
  });

  core.mine_blocks(1);

  let response = ord.json_request(format!("/tx/{cat_txid}"));
  assert_eq!(response.status(), StatusCode::OK);

  let body = response.text().unwrap();
  assert!(
    !body.contains("inscription"),
    "JSON /tx/ response should not contain 'inscription', got: {body}"
  );
  assert!(
    body.contains("cat_count"),
    "JSON /tx/ response should contain 'cat_count', got: {body}"
  );
}

#[test]
fn cat21_json_output_uses_cat_terminology() {
  let core = mockcore::spawn();
  core.mine_blocks(1);

  let ord = TestServer::spawn_with_args(&core, &["--index-cat21"]);

  let cat_txid = core.broadcast_tx(TransactionTemplate {
    inputs: &[(1, 0, 0, Witness::new())],
    lock_time: 21,
    ..default()
  });

  core.mine_blocks(1);

  let response = ord.json_request(format!("/output/{cat_txid}:0"));
  assert_eq!(response.status(), StatusCode::OK);

  let body = response.text().unwrap();
  assert!(
    !body.contains("inscription"),
    "JSON /output/ response should not contain 'inscription', got: {body}"
  );
  assert!(
    body.contains("cats"),
    "JSON /output/ response should contain 'cats', got: {body}"
  );
}

#[test]
fn cat21_json_block_uses_cat_terminology() {
  let core = mockcore::spawn();
  core.mine_blocks(1);

  let ord = TestServer::spawn_with_args(&core, &["--index-cat21"]);

  core.broadcast_tx(TransactionTemplate {
    inputs: &[(1, 0, 0, Witness::new())],
    lock_time: 21,
    ..default()
  });

  core.mine_blocks(1);

  let response = ord.json_request("/block/2");
  assert_eq!(response.status(), StatusCode::OK);

  let body = response.text().unwrap();
  assert!(
    !body.contains("inscription"),
    "JSON /block/ response should not contain 'inscription', got: {body}"
  );
  assert!(
    body.contains("cats"),
    "JSON /block/ response should contain 'cats', got: {body}"
  );
}

#[test]
fn cat21_sat_name_preserved_in_json() {
  let core = mockcore::spawn();
  core.mine_blocks(1);

  let ord = TestServer::spawn_with_args(&core, &["--index-cat21", "--index-sats"]);

  // Sat named "inscription" (sat #749485600560504)
  let response = ord.json_request("/sat/749485600560504");
  assert_eq!(response.status(), StatusCode::OK);

  let body = response.text().unwrap();
  // The sat name must be "inscription", not "cat"
  assert!(
    body.contains("\"name\":\"inscription\""),
    "sat name should be 'inscription', got: {body}"
  );
  // But the field name should still be renamed
  assert!(
    !body.contains("\"inscriptions\""),
    "field name 'inscriptions' should be renamed to 'cats', got: {body}"
  );
}

#[test]
fn cat21_sat_name_preserved_in_html() {
  let core = mockcore::spawn();
  core.mine_blocks(1);

  let ord = TestServer::spawn_with_args(&core, &["--index-cat21", "--index-sats"]);

  // Sat named "inscription"
  ord.assert_response_regex(
    "/sat/749485600560504",
    r".*<dt>name</dt><dd>inscription</dd>.*",
  );
}

#[test]
fn two_cat21_transactions_in_same_block() {
  let core = mockcore::spawn();
  core.mine_blocks(2);

  let ord = TestServer::spawn_with_args(&core, &["--index-cat21"]);

  // Two cat txs in the same block (using different UTXOs)
  let cat_txid_0 = core.broadcast_tx(TransactionTemplate {
    inputs: &[(1, 0, 0, Witness::new())],
    lock_time: 21,
    ..default()
  });
  let cat_txid_1 = core.broadcast_tx(TransactionTemplate {
    inputs: &[(2, 0, 0, Witness::new())],
    lock_time: 21,
    ..default()
  });

  core.mine_blocks(1);

  let id_0 = InscriptionId {
    txid: cat_txid_0,
    index: 0,
  };
  let id_1 = InscriptionId {
    txid: cat_txid_1,
    index: 0,
  };

  // Both should be indexed with sequential numbers
  ord.assert_response_regex(format!("/inscription/{id_0}"), r".*<h1>Cat 0</h1>.*");
  ord.assert_response_regex(format!("/inscription/{id_1}"), r".*<h1>Cat 1</h1>.*");
}

#[test]
fn cats_paginated_url_rewrites_to_inscriptions() {
  let core = mockcore::spawn();
  core.mine_blocks(1);

  let ord = TestServer::spawn_with_args(&core, &["--index-cat21"]);

  core.broadcast_tx(TransactionTemplate {
    inputs: &[(1, 0, 0, Witness::new())],
    lock_time: 21,
    ..default()
  });

  core.mine_blocks(1);

  // /cats/0 should serve the same content as /inscriptions/0
  ord.assert_response_regex("/cats/0", r".*<h1>All Cats</h1>.*");
}

#[test]
fn index_cat21_and_no_index_inscriptions_are_mutually_exclusive() {
  CommandBuilder::new("--index-cat21 --no-index-inscriptions settings")
    .stderr_regex(".*--index-cat21 and --no-index-inscriptions are mutually exclusive.*")
    .expected_exit_code(1)
    .run_and_extract_stdout();
}

#[test]
fn without_index_cat21_flag_nlocktime21_is_not_indexed() {
  let core = mockcore::spawn();
  core.mine_blocks(1);

  // No --index-cat21 flag
  let ord = TestServer::spawn(&core);

  let txid = core.broadcast_tx(TransactionTemplate {
    inputs: &[(1, 0, 0, Witness::new())],
    lock_time: 21,
    ..default()
  });

  core.mine_blocks(1);

  let inscription_id = InscriptionId { txid, index: 0 };

  // Without --index-cat21, nLockTime=21 should NOT be treated as an inscription
  let response = ord.request(format!("/inscription/{inscription_id}"));
  assert_eq!(response.status(), StatusCode::NOT_FOUND);
}
#[test]
fn cat21_json_api_returns_weight_size_and_minted_by() {
  let core = mockcore::spawn();
  core.mine_blocks(1);

  let ord = TestServer::spawn_with_args(&core, &["--index-cat21"]);

  let cat_txid = core.broadcast_tx(TransactionTemplate {
    inputs: &[(1, 0, 0, Witness::new())],
    lock_time: 21,
    ..default()
  });

  core.mine_blocks(1);

  let inscription_id = InscriptionId {
    txid: cat_txid,
    index: 0,
  };

  let response = ord.json_request(format!("/inscription/{inscription_id}"));
  assert_eq!(response.status(), StatusCode::OK);

  let json: api::Inscription = serde_json::from_str(&response.text().unwrap()).unwrap();
  assert!(json.weight > 0, "weight should be > 0");
  assert!(json.size > 0, "size should be > 0");
  assert!(json.minted_by.is_some(), "minted_by should be set");
}

#[test]
fn cat21_inscription_page_shows_minted_by_and_current_owner() {
  let core = mockcore::spawn();
  core.mine_blocks(1);

  let ord = TestServer::spawn_with_args(&core, &["--index-cat21", "--index-addresses"]);

  let cat_txid = core.broadcast_tx(TransactionTemplate {
    inputs: &[(1, 0, 0, Witness::new())],
    lock_time: 21,
    ..default()
  });

  core.mine_blocks(1);

  let inscription_id = InscriptionId {
    txid: cat_txid,
    index: 0,
  };

  // Should show "minted by" and "current owner" (renamed from "address")
  ord.assert_response_regex(
    format!("/inscription/{inscription_id}"),
    r".*<dt>minted by</dt>.*<dt>current owner</dt>.*",
  );
}

#[test]
fn cat21_inscription_page_shows_fee_rate_weight_and_size() {
  let core = mockcore::spawn();
  core.mine_blocks(1);

  let ord = TestServer::spawn_with_args(&core, &["--index-cat21"]);

  let cat_txid = core.broadcast_tx(TransactionTemplate {
    inputs: &[(1, 0, 0, Witness::new())],
    lock_time: 21,
    fee: 5000,
    ..default()
  });

  core.mine_blocks(1);

  let inscription_id = InscriptionId {
    txid: cat_txid,
    index: 0,
  };

  ord.assert_response_regex(
    format!("/inscription/{inscription_id}"),
    r".*<dt>fee rate</dt>.*sat/vB.*<dt>weight</dt>.*WU.*<dt>size</dt>.*bytes.*",
  );
}

#[test]
fn cat21_inscriptions_block_json_includes_cat_numbers() {
  let core = mockcore::spawn();
  core.mine_blocks(1);

  let ord = TestServer::spawn_with_args(&core, &["--index-cat21"]);

  // Two cats in the same block
  core.broadcast_tx(TransactionTemplate {
    inputs: &[(1, 0, 0, Witness::new())],
    lock_time: 21,
    ..default()
  });

  core.mine_blocks(1);

  let response = ord.json_request("/inscriptions/block/2");
  assert_eq!(response.status(), StatusCode::OK);

  let body = response.text().unwrap();
  // Should contain cat_numbers array with cat #0
  assert!(
    body.contains("\"cat_numbers\":[0]"),
    "block inscriptions should include cat_numbers, got: {body}"
  );
}

#[test]
fn cat21_address_json_includes_cat_numbers() {
  let core = mockcore::spawn();
  core.mine_blocks(1);

  let ord = TestServer::spawn_with_args(
    &core,
    &["--index-cat21", "--index-sats", "--index-addresses"],
  );

  core.broadcast_tx(TransactionTemplate {
    inputs: &[(1, 0, 0, Witness::new())],
    lock_time: 21,
    ..default()
  });

  core.mine_blocks(1);

  // Get the address from the cat's JSON
  let response = ord.json_request("/inscriptions/block/2");
  let inscriptions: api::Inscriptions = serde_json::from_str(&response.text().unwrap()).unwrap();
  let cat_id = &inscriptions.ids[0];

  let cat_json: api::Inscription = serde_json::from_str(
    &ord
      .json_request(format!("/inscription/{cat_id}"))
      .text()
      .unwrap(),
  )
  .unwrap();

  if let Some(address) = cat_json.address {
    let response = ord.json_request(format!("/address/{address}"));
    assert_eq!(response.status(), StatusCode::OK);

    let body = response.text().unwrap();
    assert!(
      body.contains("\"cat_numbers\""),
      "address JSON should include cat_numbers, got: {body}"
    );
  }
}

#[test]
fn cat21_wallet_in_cat_mode_reads_cat_server() {
  let core = mockcore::spawn();

  // A cat21-ord server renames inscription→cat in every response body.
  let ord = TestServer::spawn_with_args(&core, &["--index-cat21", "--index-sats"]);

  create_wallet(&core, &ord);

  core.mine_blocks(1);

  // With --index-cat21 the wallet un-cats every ord response, so building the
  // wallet (which reads /outputs, /inscriptions and /status) succeeds against a
  // cat server.
  let balance = CommandBuilder::new("--index-cat21 wallet balance")
    .core(&core)
    .ord(&ord)
    .run_and_deserialize_output::<Balance>();

  assert_eq!(balance.cardinal, 50 * COIN_VALUE);
}

#[test]
fn wallet_without_cat21_flag_cannot_parse_cat_server_responses() {
  let core = mockcore::spawn();

  let ord = TestServer::spawn_with_args(&core, &["--index-cat21", "--index-sats"]);

  create_wallet(&core, &ord);

  core.mine_blocks(1);

  // Without --index-cat21 the wallet does not un-cat responses, so deserialising
  // /status into api::Status fails on the server-renamed field name.
  CommandBuilder::new("wallet balance")
    .core(&core)
    .ord(&ord)
    .expected_exit_code(1)
    .stderr_regex(".*blessed_inscriptions.*")
    .run_and_extract_stdout();
}

/// `Access-Control-Allow-Origin` of a GET to `path` from `origin` (no Origin
/// header when `None`), and whether `Vary` names `Origin`.
fn cors_get(ord: &TestServer, path: &str, origin: Option<&str>) -> (Option<String>, bool) {
  let mut request = reqwest::blocking::Client::new().get(ord.url().join(path).unwrap());
  if let Some(origin) = origin {
    request = request.header(reqwest::header::ORIGIN, origin);
  }
  let response = request.send().unwrap();
  let allow_origin = response
    .headers()
    .get(reqwest::header::ACCESS_CONTROL_ALLOW_ORIGIN)
    .map(|value| value.to_str().unwrap().to_string());
  let vary_origin = response
    .headers()
    .get_all(reqwest::header::VARY)
    .iter()
    .any(|value| value.to_str().unwrap().to_lowercase().contains("origin"));
  (allow_origin, vary_origin)
}

#[test]
fn cors_allows_the_family_sites_and_localhost_on_explorer_routes() {
  let core = mockcore::spawn();
  let ord = TestServer::spawn_with_args(&core, &["--index-cat21"]);

  for origin in [
    "https://ordpool.space",
    "https://cat21.space",
    "https://cubes.haushoppe.art",
    "http://localhost",
    "http://localhost:4200",
    "http://127.0.0.1:3333",
  ] {
    assert_eq!(
      cors_get(&ord, "/status", Some(origin)),
      (Some(origin.to_string()), true),
      "{origin}"
    );
  }

  // The fallback (a 404 here) answers the same origins.
  assert_eq!(
    cors_get(&ord, "/no-such-route", Some("https://cat21.space")),
    (Some("https://cat21.space".to_string()), true)
  );
}

#[test]
fn cors_refuses_other_origins_on_explorer_routes() {
  let core = mockcore::spawn();
  let ord = TestServer::spawn_with_args(&core, &["--index-cat21"]);

  for origin in [
    "https://evil.example",
    "null",
    "http://cat21.space",
    "https://cat21.space.evil.example",
    "https://evil-cat21.space",
    "http://localhost.evil.example",
    "http://localhost:",
    "http://localhost:42x",
    "https://localhost:4200",
  ] {
    let (allow_origin, _) = cors_get(&ord, "/status", Some(origin));
    assert_eq!(allow_origin, None, "{origin}");
  }

  assert_eq!(cors_get(&ord, "/status", None).0, None);
}

#[test]
fn cors_preflight_answers_only_allowed_origins() {
  let core = mockcore::spawn();
  let ord = TestServer::spawn_with_args(&core, &["--index-cat21"]);

  let preflight = |origin: &str| {
    reqwest::blocking::Client::new()
      .request(
        reqwest::Method::OPTIONS,
        ord.url().join("/outputs").unwrap(),
      )
      .header(reqwest::header::ORIGIN, origin)
      .header(reqwest::header::ACCESS_CONTROL_REQUEST_METHOD, "POST")
      .header(
        reqwest::header::ACCESS_CONTROL_REQUEST_HEADERS,
        "content-type",
      )
      .send()
      .unwrap()
      .headers()
      .get(reqwest::header::ACCESS_CONTROL_ALLOW_ORIGIN)
      .map(|value| value.to_str().unwrap().to_string())
  };

  assert_eq!(
    preflight("https://cubes.haushoppe.art"),
    Some("https://cubes.haushoppe.art".to_string())
  );
  assert_eq!(preflight("https://evil.example"), None);
}

#[test]
fn cors_keeps_any_origin_on_recursive_and_content_routes() {
  let core = mockcore::spawn();
  let ord = TestServer::spawn_with_args(&core, &["--index-cat21"]);

  // A content route answers CORS whether or not the inscription exists.
  let content = format!("/content/{}i0", "0".repeat(64));

  for path in ["/r/blockheight", "/blockheight", content.as_str()] {
    for origin in [Some("null"), Some("https://evil.example"), None] {
      assert_eq!(
        cors_get(&ord, path, origin).0,
        Some("*".to_string()),
        "{path} {origin:?}"
      );
    }
  }
}

#[test]
fn cors_without_index_cat21_allows_any_origin() {
  let core = mockcore::spawn();
  let ord = TestServer::spawn(&core);

  assert_eq!(
    cors_get(&ord, "/status", Some("https://evil.example")).0,
    Some("*".to_string())
  );
}

// -- load limits: address output cap, null outpoint, batch limit default,
// -- concurrency limit and request timeout

/// A regtest address holding `outputs` outputs, read from the first output's
/// JSON (mockcore pays every output of a template to the same script).
fn address_with_outputs(core: &mockcore::Handle, ord: &TestServer, outputs: usize) -> String {
  let txid = core.broadcast_tx(TransactionTemplate {
    inputs: &[(1, 0, 0, Witness::new())],
    outputs,
    ..default()
  });

  core.mine_blocks(1);

  let output: api::Output = serde_json::from_str(
    &ord
      .json_request(format!("/output/{txid}:0"))
      .text()
      .unwrap(),
  )
  .unwrap();

  output.address.unwrap().assume_checked().to_string()
}

#[test]
fn address_routes_refuse_an_address_with_more_outputs_than_the_address_output_limit() {
  let core = mockcore::spawn();
  core.mine_blocks(1);

  let at_limit = TestServer::spawn_with_server_args(
    &core,
    &["--index-cat21", "--index-addresses"],
    &["--address-output-limit", "2"],
  );

  let address = address_with_outputs(&core, &at_limit, 2);

  for path in [format!("/address/{address}"), format!("/outputs/{address}")] {
    assert_eq!(
      at_limit.json_request(&path).status(),
      StatusCode::OK,
      "{path}"
    );
  }

  let over_limit = TestServer::spawn_with_server_args(
    &core,
    &["--index-cat21", "--index-addresses"],
    &["--address-output-limit", "1"],
  );

  for path in [format!("/address/{address}"), format!("/outputs/{address}")] {
    let response = over_limit.json_request(&path);
    assert_eq!(response.status(), StatusCode::BAD_REQUEST, "{path}");
    assert_eq!(
      response.text().unwrap(),
      format!("address {address} has 2 outputs, more than the limit of 1 per request"),
      "{path}"
    );
  }
}

#[test]
fn address_routes_ignore_the_batch_limit() {
  let core = mockcore::spawn();
  core.mine_blocks(1);

  let ord = TestServer::spawn_with_server_args(
    &core,
    &["--index-cat21", "--index-addresses"],
    &["--batch-limit", "1"],
  );

  let address = address_with_outputs(&core, &ord, 2);

  for path in [format!("/address/{address}"), format!("/outputs/{address}")] {
    assert_eq!(ord.json_request(&path).status(), StatusCode::OK, "{path}");
  }
}

#[test]
fn address_output_limit_without_index_cat21_applies_only_when_given() {
  let core = mockcore::spawn();
  core.mine_blocks(1);

  let unlimited = TestServer::spawn_with_args(&core, &["--index-addresses"]);

  let address = address_with_outputs(&core, &unlimited, 2);

  for path in [format!("/address/{address}"), format!("/outputs/{address}")] {
    assert_eq!(
      unlimited.json_request(&path).status(),
      StatusCode::OK,
      "{path}"
    );
  }

  let limited = TestServer::spawn_with_server_args(
    &core,
    &["--index-addresses"],
    &["--address-output-limit", "1"],
  );

  for path in [format!("/address/{address}"), format!("/outputs/{address}")] {
    assert_eq!(
      limited.json_request(&path).status(),
      StatusCode::BAD_REQUEST,
      "{path}"
    );
  }
}

#[test]
fn null_and_unbound_outpoints_are_refused_on_single_output_routes() {
  let core = mockcore::spawn();
  let ord = TestServer::spawn_with_args(&core, &["--index-cat21", "--index-sats"]);

  for outpoint in [
    format!("{}:4294967295", "0".repeat(64)),
    format!("{}:0", "0".repeat(64)),
  ] {
    for path in [format!("/output/{outpoint}"), format!("/r/utxo/{outpoint}")] {
      let response = ord.json_request(&path);
      assert_eq!(response.status(), StatusCode::BAD_REQUEST, "{path}");
      assert_eq!(
        response.text().unwrap(),
        format!("outpoint {outpoint} may not be queried"),
        "{path}"
      );
    }
  }
}

#[test]
fn null_outpoint_without_index_cat21_is_answered() {
  let core = mockcore::spawn();
  let ord = TestServer::spawn_with_args(&core, &["--index-sats"]);

  let response = ord.json_request(format!("/output/{}:4294967295", "0".repeat(64)));
  assert_eq!(response.status(), StatusCode::OK);
}

fn post_outputs(ord: &TestServer, count: usize) -> reqwest::blocking::Response {
  let outpoints = vec![format!("{}:0", "1".repeat(64)); count];

  reqwest::blocking::Client::new()
    .post(ord.url().join("/outputs").unwrap())
    .header(reqwest::header::ACCEPT, "application/json")
    .json(&outpoints)
    .send()
    .unwrap()
}

#[test]
fn batch_limit_defaults_to_1000_with_index_cat21() {
  let core = mockcore::spawn();
  let ord = TestServer::spawn_with_args(&core, &["--index-cat21"]);

  let response = post_outputs(&ord, 1001);
  assert_eq!(response.status(), StatusCode::BAD_REQUEST);
  assert_eq!(
    response.text().unwrap(),
    "request for 1001 items exceeds batch limit of 1000"
  );

  // At the limit the batch is looked up, and the unknown outpoint is a 404.
  assert_eq!(post_outputs(&ord, 1000).status(), StatusCode::NOT_FOUND);
}

#[test]
fn batch_sat_range_limit_defaults_to_100000_with_index_cat21() {
  let core = mockcore::spawn();
  core.mine_blocks(101);
  let inputs = (1..=101)
    .map(|height| (height, 0, 0, Witness::new()))
    .collect::<Vec<_>>();
  let txid = core.broadcast_tx(TransactionTemplate {
    inputs: &inputs,
    ..default()
  });
  core.mine_blocks(1);
  let output = OutPoint::new(txid, 0);

  let ord = TestServer::spawn_with_args(&core, &["--index-cat21", "--index-sats"]);
  ord.sync_server();
  assert_eq!(post_outpoints(&ord, &[output; 990]).0, StatusCode::OK);
  assert_eq!(
    post_outpoints(&ord, &[output; 991]).0,
    StatusCode::BAD_REQUEST
  );

  let ord = TestServer::spawn_with_args(&core, &["--index-sats"]);
  ord.sync_server();
  assert_eq!(post_outpoints(&ord, &[output; 991]).0, StatusCode::OK);
}

#[test]
fn batch_limit_without_index_cat21_has_no_default() {
  let core = mockcore::spawn();
  let ord = TestServer::spawn(&core);

  assert_eq!(post_outputs(&ord, 1001).status(), StatusCode::NOT_FOUND);
}

/// A request that stays in flight for as long as the test holds the returned
/// stream: `/content/<id>` for an inscription the index does not have is
/// passed to `--proxy`, a listener that accepts and never answers. Dropping
/// the stream ends the proxied request, and with it the handler.
struct StalledRequest {
  listener: TcpListener,
  path: String,
}

impl StalledRequest {
  fn new() -> Self {
    Self {
      listener: TcpListener::bind("127.0.0.1:0").unwrap(),
      path: format!("/content/{}i0", "1".repeat(64)),
    }
  }

  fn proxy(&self) -> String {
    format!("http://{}/", self.listener.local_addr().unwrap())
  }

  /// Starts the request and returns once the handler is inside the proxy
  /// call, holding a running slot.
  fn start(
    &self,
    ord: &TestServer,
  ) -> (
    thread::JoinHandle<(StatusCode, String)>,
    std::net::TcpStream,
  ) {
    let url = ord.url().join(&self.path).unwrap();
    let handle = thread::spawn(move || {
      let response = reqwest::blocking::get(url).unwrap();
      let status = response.status();
      (status, response.text().unwrap())
    });
    let (stream, _) = self.listener.accept().unwrap();
    (handle, stream)
  }
}

/// Status, `Retry-After` and body of a GET that skips `json_request`'s index
/// sync, because the sync request would itself pass the load limit.
fn get_unsynced(ord: &TestServer, path: &str) -> (StatusCode, Option<String>, String) {
  let response = reqwest::blocking::get(ord.url().join(path).unwrap()).unwrap();
  let status = response.status();
  let retry_after = response
    .headers()
    .get(reqwest::header::RETRY_AFTER)
    .map(|value| value.to_str().unwrap().to_string());
  (status, retry_after, response.text().unwrap())
}

#[test]
fn requests_beyond_the_running_and_waiting_slots_get_503_with_retry_after() {
  let core = mockcore::spawn();
  let stalled = StalledRequest::new();
  let ord = TestServer::spawn_with_server_args(
    &core,
    &["--index-cat21"],
    &[
      "--proxy",
      &stalled.proxy(),
      "--max-concurrent-requests",
      "1",
      "--request-timeout",
      "30s",
    ],
  );

  // One request runs, one slot is left in the waiting room.
  let (running, stream) = stalled.start(&ord);

  // Of two more requests, one takes the waiting slot and the other is
  // refused at once. Which one is up to the scheduler, so the first answer to
  // arrive is the refusal: the waiting one cannot finish while the stalled
  // request holds the only running slot.
  let (tx, rx) = std::sync::mpsc::channel();
  for _ in 0..2 {
    let tx = tx.clone();
    let url = ord.url().join("/blockcount").unwrap();
    thread::spawn(move || {
      let response = reqwest::blocking::get(url).unwrap();
      let retry_after = response
        .headers()
        .get(reqwest::header::RETRY_AFTER)
        .map(|value| value.to_str().unwrap().to_string());
      let access_control = response
        .headers()
        .get(reqwest::header::ACCESS_CONTROL_ALLOW_ORIGIN)
        .map(|value| value.to_str().unwrap().to_string());
      tx.send((
        response.status(),
        retry_after,
        access_control,
        response.text().unwrap(),
      ))
      .unwrap();
    });
  }

  assert_eq!(
    rx.recv().unwrap(),
    (
      StatusCode::SERVICE_UNAVAILABLE,
      Some("30".to_string()),
      Some("*".to_string()),
      "server busy, retry later".to_string()
    )
  );

  // Ending the stalled request frees the running slot for the waiting one.
  drop(stream);

  let (status, retry_after, _, _) = rx.recv().unwrap();
  assert_eq!((status, retry_after), (StatusCode::OK, None));

  assert_ne!(running.join().unwrap().0, StatusCode::SERVICE_UNAVAILABLE);
}

#[test]
fn a_request_past_the_timeout_gets_504_and_its_work_keeps_its_slot() {
  let core = mockcore::spawn();
  let stalled = StalledRequest::new();
  let ord = TestServer::spawn_with_server_args(
    &core,
    &["--index-cat21"],
    &[
      "--proxy",
      &stalled.proxy(),
      "--max-concurrent-requests",
      "1",
      "--request-timeout",
      "1s",
    ],
  );

  // The handler is stuck in a synchronous proxy call that no timeout can
  // interrupt; its client still gets the 504.
  let (running, stream) = stalled.start(&ord);
  assert_eq!(
    running.join().unwrap(),
    (StatusCode::GATEWAY_TIMEOUT, "request timed out".to_string())
  );

  // The stuck work still holds the only running slot, so a cheap request
  // waits and times out too, instead of running beside it.
  assert_eq!(
    get_unsynced(&ord, "/blockcount"),
    (
      StatusCode::GATEWAY_TIMEOUT,
      None,
      "request timed out".to_string()
    )
  );

  // A request that timed out while waiting gave its waiting slot back: the
  // next one waits again (504) instead of being refused (503).
  assert_eq!(
    get_unsynced(&ord, "/blockcount"),
    (
      StatusCode::GATEWAY_TIMEOUT,
      None,
      "request timed out".to_string()
    )
  );

  // Once the stuck work ends, the slot is free again.
  drop(stream);

  assert_eq!(get_unsynced(&ord, "/blockcount").0, StatusCode::OK);
}

#[test]
fn a_batch_past_the_timeout_stops_and_frees_its_slot() {
  let core = mockcore::spawn();
  let ord = TestServer::spawn_with_server_args(
    &core,
    &["--index-cat21"],
    &["--max-concurrent-requests", "1", "--request-timeout", "1s"],
  );

  let outpoints = spent_outputs(&core, 5, 1);
  ord.sync_server();

  // The node answers nothing while its state is locked, so the batch is stuck
  // in its first lookup when its time runs out.
  let state = core.state();
  let calls = state.get_raw_transaction_calls;
  assert_eq!(
    post_outpoints(&ord, &outpoints),
    (StatusCode::GATEWAY_TIMEOUT, "request timed out".to_string())
  );
  drop(state);

  // The next request gets the only running slot once the batch has left it,
  // and the batch has fetched none of its five transactions by then.
  assert_eq!(get_unsynced(&ord, "/blockcount").0, StatusCode::OK);
  assert_eq!(core.state().get_raw_transaction_calls, calls);
}

#[test]
fn an_address_listing_past_the_timeout_stops_and_frees_its_slot() {
  let core = mockcore::spawn();
  let ord = TestServer::spawn_with_server_args(
    &core,
    &["--index-cat21", "--index-addresses"],
    &["--max-concurrent-requests", "1", "--request-timeout", "1s"],
  );

  let address = core.state().new_address(false);
  core.mine_blocks(1);
  core.broadcast_tx(TransactionTemplate {
    inputs: &[(1, 0, 0, Witness::new())],
    outputs: 5,
    recipient: Some(address.clone()),
    ..default()
  });
  core.mine_blocks(1);
  ord.sync_server();

  let list = || {
    let response = reqwest::blocking::Client::new()
      .get(ord.url().join(&format!("/outputs/{address}")).unwrap())
      .header(reqwest::header::ACCEPT, "application/json")
      .send()
      .unwrap();
    (response.status(), response.text().unwrap())
  };

  let calls = core.state().get_tx_out_calls;
  let (status, body) = list();
  assert_eq!(status, StatusCode::OK);
  let listed = serde_json::from_str::<Vec<serde_json::Value>>(&body).unwrap();
  let listed = u64::try_from(listed.len()).unwrap();
  assert!(listed > 1);
  assert_eq!(core.state().get_tx_out_calls, calls + listed);

  // The node answers nothing while its state is locked, so the listing is
  // stuck in its first lookup when its time runs out.
  let state = core.state();
  let calls = state.get_tx_out_calls;
  assert_eq!(
    list(),
    (StatusCode::GATEWAY_TIMEOUT, "request timed out".to_string())
  );
  drop(state);

  // Only the lookup that was stuck still reaches the node.
  assert_eq!(get_unsynced(&ord, "/blockcount").0, StatusCode::OK);
  assert_eq!(core.state().get_tx_out_calls, calls + 1);
}

/// A cat21 wallet holding one output whose first sat carries two cats: the
/// mint cat and the bonus cat the nLockTime=21 move minted onto it. Returns
/// both cat ids and a PSBT that spends that output as the seller input and
/// pays the seller 1 BTC more than the output holds.
fn cat_utxo_with_bonus_cat_offer() -> (
  mockcore::Handle,
  TestServer,
  InscriptionId,
  InscriptionId,
  String,
) {
  let core = mockcore::spawn();

  let ord = TestServer::spawn_with_args(&core, &["--index-cat21", "--index-sats"]);

  create_wallet(&core, &ord);

  core.mine_blocks(1);

  let seller = core.state().new_address(false);

  let mint = core.broadcast_tx(TransactionTemplate {
    inputs: &[(1, 0, 0, Witness::new())],
    lock_time: 21,
    recipient: Some(seller.clone()),
    ..default()
  });

  core.mine_blocks(1);

  let bonus = core.broadcast_tx(TransactionTemplate {
    inputs: &[(2, 1, 0, Witness::new())],
    lock_time: 21,
    recipient: Some(seller.clone()),
    ..default()
  });

  core.mine_blocks(1);

  let outgoing = OutPoint {
    txid: bonus,
    vout: 0,
  };

  let tx = Transaction {
    version: Version(2),
    lock_time: LockTime::from_consensus(21),
    input: vec![TxIn {
      previous_output: outgoing,
      script_sig: ScriptBuf::new(),
      sequence: Sequence::ENABLE_RBF_NO_LOCKTIME,
      witness: Witness::new(),
    }],
    output: vec![TxOut {
      value: core.tx_by_id(bonus).output[0].value + Amount::from_btc(1.0).unwrap(),
      script_pubkey: seller.script_pubkey(),
    }],
  };

  let psbt = base64_encode(&Psbt::from_unsigned_tx(tx).unwrap().serialize());

  (
    core,
    ord,
    InscriptionId {
      txid: mint,
      index: 0,
    },
    InscriptionId {
      txid: bonus,
      index: 0,
    },
    psbt,
  )
}

#[test]
fn offer_accept_for_cat_utxo_with_bonus_cat_names_both_cats() {
  let (core, ord, mint_cat, bonus_cat, psbt) = cat_utxo_with_bonus_cat_offer();

  let accept = CommandBuilder::new(format!(
    "--index-cat21 wallet offer accept --inscription {mint_cat} --inscription {bonus_cat} \
     --amount 1btc --dry-run --psbt {psbt}"
  ))
  .core(&core)
  .ord(&ord)
  .run_and_deserialize_output::<ord::subcommand::wallet::offer::accept::Output>();

  let psbt = Psbt::deserialize(&base64_decode(&psbt).unwrap()).unwrap();

  assert_eq!(accept.txid, psbt.unsigned_tx.compute_txid());
}

#[test]
fn offer_accept_for_cat_utxo_with_bonus_cat_refuses_an_unnamed_cat() {
  let (core, ord, mint_cat, bonus_cat, psbt) = cat_utxo_with_bonus_cat_offer();

  for (named, unnamed) in [(mint_cat, bonus_cat), (bonus_cat, mint_cat)] {
    CommandBuilder::new(format!(
      "--index-cat21 wallet offer accept --inscription {named} --amount 1btc --dry-run \
       --psbt {psbt}"
    ))
    .core(&core)
    .ord(&ord)
    .expected_exit_code(1)
    .expected_stderr(format!(
      "error: unexpected outgoing inscription {unnamed}\n"
    ))
    .run_and_extract_stdout();
  }
}

#[test]
fn cat_spent_as_fee_by_a_mint_in_block_150_lands_in_the_coinbase_after_the_subsidy() {
  #[track_caller]
  fn case(network: Network, chain: &str, index_sats: bool, subsidy: u64) {
    let core = mockcore::builder().network(network).build();
    core.mine_blocks(1);

    let mut args = vec!["--chain", chain, "--index-cat21"];

    if index_sats {
      args.push("--index-sats");
    }

    let ord = TestServer::spawn_with_args(&core, &args);

    // Mint a cat onto a 15,000-sat output.
    let cat_txid = core.broadcast_tx(TransactionTemplate {
      inputs: &[(1, 0, 0, Witness::new())],
      lock_time: 21,
      outputs: 2,
      output_values: &[15_000, 50 * COIN_VALUE - 15_000],
      ..default()
    });

    core.mine_blocks(148);

    // The next block is at height 150, the first halving on regtest and an
    // ordinary block on every other chain. A mint funded by a 50 BTC coin and
    // the cat coin pays the whole cat coin as fee, so the cat's sat goes to
    // the miner.
    let mint_txid = core.broadcast_tx(TransactionTemplate {
      inputs: &[(3, 0, 0, Witness::new()), (2, 1, 0, Witness::new())],
      lock_time: 21,
      outputs: 1,
      fee: 15_000,
      ..default()
    });

    let coinbase = core.mine_blocks(1)[0].txdata[0].clone();

    assert_eq!(coinbase.output[0].value.to_sat(), subsidy + 15_000);

    let cat = |txid: Txid| {
      let response = ord.json_request(format!("/inscription/{}", InscriptionId { txid, index: 0 }));
      assert_eq!(response.status(), StatusCode::OK);
      serde_json::from_str::<serde_json::Value>(&response.text().unwrap()).unwrap()
    };

    let spent = cat(cat_txid);

    assert_eq!(
      spent["satpoint"],
      format!("{}:0:{subsidy}", coinbase.compute_txid())
    );

    if index_sats {
      assert_eq!(spent["sat"], 50 * COIN_VALUE);

      let response = ord.json_request(format!("/sat/{}", 50 * COIN_VALUE));
      assert_eq!(response.status(), StatusCode::OK);
      let sat = serde_json::from_str::<serde_json::Value>(&response.text().unwrap()).unwrap();
      assert_eq!(sat["satpoint"], spent["satpoint"]);
    }

    assert_eq!(cat(mint_txid)["satpoint"], format!("{mint_txid}:0:0"));
  }

  for index_sats in [false, true] {
    case(Network::Bitcoin, "mainnet", index_sats, 50 * COIN_VALUE);
    case(Network::Testnet, "testnet", index_sats, 50 * COIN_VALUE);
    case(Network::Testnet4, "testnet4", index_sats, 50 * COIN_VALUE);
    case(Network::Signet, "signet", index_sats, 50 * COIN_VALUE);
    case(Network::Regtest, "regtest", index_sats, 25 * COIN_VALUE);
  }
}

/// With `--index-inscription-history`, every cat move is a history row: cats
/// are inscriptions to the index, so the upstream recorder covers them as is.
#[test]
fn cat_moves_are_recorded_with_inscription_history() {
  let core = mockcore::spawn();
  core.mine_blocks(2);

  let ord = TestServer::spawn_with_args(&core, &["--index-cat21", "--index-inscription-history"]);

  let mint_txid = core.broadcast_tx(TransactionTemplate {
    inputs: &[(1, 0, 0, Witness::new())],
    lock_time: 21,
    ..default()
  });
  core.mine_blocks(1);

  // A real envelope is not a cat and leaves no row in cat mode.
  let envelope_txid = core.broadcast_tx(TransactionTemplate {
    inputs: &[(
      2,
      0,
      0,
      envelope(&[b"ord", &[1], b"text/plain", &[], b"hello"]),
    )],
    ..default()
  });
  core.mine_blocks(1);

  // A plain move: locktime 0, no bonus cat.
  let move_txid = core.broadcast_tx(TransactionTemplate {
    inputs: &[(3, 1, 0, Witness::new())],
    ..default()
  });
  core.mine_blocks(1);

  // A move with nLockTime=21: the cat moves and a bonus cat is minted.
  let bonus_txid = core.broadcast_tx(TransactionTemplate {
    inputs: &[(5, 1, 0, Witness::new())],
    lock_time: 21,
    ..default()
  });
  core.mine_blocks(1);

  let mint = InscriptionId {
    txid: mint_txid,
    index: 0,
  };

  // The text layer renames `inscription` to `cat` in JSON keys.
  let history = |path: String| {
    let response = ord.json_request(path);
    assert_eq!(response.status(), StatusCode::OK);
    serde_json::from_str::<serde_json::Value>(&response.text().unwrap()).unwrap()["moves"]
      .as_array()
      .unwrap()
      .iter()
      .map(|m| {
        (
          m["height"].as_u64().unwrap(),
          m["txid"].as_str().unwrap().to_string(),
          m["cat_id"].as_str().unwrap().to_string(),
          m["cat_id"] == format!("{}i0", m["txid"].as_str().unwrap()),
        )
      })
      .collect::<Vec<_>>()
  };

  let bonus = InscriptionId {
    txid: bonus_txid,
    index: 0,
  };

  pretty_assert_eq!(
    history(format!("/history/inscription/{mint}")),
    [
      (3, mint_txid.to_string(), mint.to_string(), true),
      (5, move_txid.to_string(), mint.to_string(), false),
      (6, bonus_txid.to_string(), mint.to_string(), false),
    ]
  );

  // The moved cat and the bonus cat, in the order ord places them.
  let mut bonus_moves = history(format!("/history/tx/{bonus_txid}"));
  bonus_moves.sort();
  let mut expected = vec![
    (6, bonus_txid.to_string(), mint.to_string(), false),
    (6, bonus_txid.to_string(), bonus.to_string(), true),
  ];
  expected.sort();
  pretty_assert_eq!(bonus_moves, expected);

  assert!(history(format!("/history/tx/{envelope_txid}")).is_empty());

  // The text layer turns the transaction page's section into "Cat Moves".
  ord.assert_response_regex(
    format!("/tx/{move_txid}"),
    format!(r".*<h2>Cat Moves</h2>.*<a href=/cat/{mint}>Cat 0</a>.*"),
  );
}

/// In cat mode the history links read `/history/cat/`, so they must resolve;
/// "current owner" names the cat's own address row, never a row of its
/// history.
#[test]
fn cat_history_links_resolve_and_only_the_owner_row_is_current_owner() {
  let core = mockcore::spawn();
  core.mine_blocks(2);

  let ord = TestServer::spawn_with_args(&core, &["--index-cat21", "--index-inscription-history"]);

  let mint_txid = core.broadcast_tx(TransactionTemplate {
    inputs: &[(1, 0, 0, Witness::new())],
    lock_time: 21,
    ..default()
  });
  core.mine_blocks(1);

  core.broadcast_tx(TransactionTemplate {
    inputs: &[(3, 1, 0, Witness::new())],
    ..default()
  });
  core.mine_blocks(1);

  let mint = InscriptionId {
    txid: mint_txid,
    index: 0,
  };

  let cat_page = ord.request(format!("/cat/{mint}")).text().unwrap();
  assert!(
    cat_page.contains(&format!("<a href=/history/cat/{mint}>all (2)</a>")),
    "{cat_page}"
  );
  assert_eq!(cat_page.matches("<dt>current owner</dt>").count(), 1);
  assert_eq!(cat_page.matches("<dt>recipient</dt>").count(), 2);

  let history = ord.request(format!("/history/cat/{mint}"));
  assert_eq!(history.status(), StatusCode::OK);
  let history = history.text().unwrap();
  assert!(
    history.contains("<title>Cat 0 History</title>"),
    "{history}"
  );
  assert_eq!(history.matches("<dt>current owner</dt>").count(), 0);
  assert_eq!(history.matches("<dt>recipient</dt>").count(), 2);
}

// CAT-21 😺 - END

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
// CAT-21 😺 - END

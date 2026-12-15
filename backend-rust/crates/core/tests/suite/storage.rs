//! `LocalDiskStorageAdapter`, rota local assinada e fake de objetos.

use chrono::Duration;
use futures_executor::block_on;
use genova_core::application::ports::{ObjectStorePort, StorageError};
use genova_core::infrastructure::storage::{Assinado, chave_valida};
use genova_core::presentation::App;
use genova_core::presentation::http::{HttpRequest, HttpResponse, Method};
use genova_core::testing::{Fakes, fakes};

/// Converte a URL assinada em requisição, como o worker faz.
fn requisicao(method: Method, url: &str) -> HttpRequest {
    let (path, query) = url.split_once('?').expect("query");
    let mut req = HttpRequest::new(method, path);
    for par in query.split('&') {
        let (nome, valor) = par.split_once('=').expect("par");
        req = req.query_value(nome, &valor.replace("%2F", "/").replace("%2B", "+"));
    }
    req
}

fn enviar(app: &App, req: HttpRequest) -> HttpResponse {
    block_on(app.handle(req))
}

fn upload(f: &Fakes, key: &str, corpo: &[u8], content_type: &str) -> HttpResponse {
    let url = block_on(
        f.state
            .storage
            .presign_put(key, "application/pdf", 100_000, 300),
    )
    .expect("put")
    .url;
    let mut req = requisicao(Method::Put, &url).header_value("content-type", content_type);
    req.body = corpo.to_vec();
    enviar(&App::new(f.state.clone()), req)
}

#[test]
fn upload_e_download_por_url_assinada() {
    let f = fakes();
    // Maior que o limite de 64 KB da API: a rota de upload aceita até 5 MB.
    let corpo = vec![7u8; 70_000];
    let res = upload(&f, "comprovantes/a.pdf", &corpo, "application/pdf");
    assert_eq!(res.status, 204);

    let url = block_on(f.state.storage.presign_get("comprovantes/a.pdf", 300))
        .expect("get")
        .url;
    let res = enviar(&App::new(f.state.clone()), requisicao(Method::Get, &url));
    assert_eq!(res.status, 200);
    assert_eq!(res.body, corpo);
    assert_eq!(res.header("content-type"), Some("application/pdf"));
    assert_eq!(res.header("content-disposition"), Some("attachment"));
}

#[test]
fn url_de_envio_ainda_valida_nao_sobrescreve_o_arquivo() {
    let f = fakes();
    assert_eq!(
        upload(&f, "c/a.pdf", b"original", "application/pdf").status,
        204
    );
    let res = upload(&f, "c/a.pdf", b"trocado", "application/pdf");
    assert_eq!(res.status, 409);
    assert_eq!(res.body_json()["code"], "ERR_ARQUIVO_JA_ENVIADO");
    let guardado = block_on(f.storage.get("c/a.pdf"))
        .expect("get")
        .expect("objeto");
    assert_eq!(guardado.bytes, b"original");
}

#[test]
fn url_expirada_adulterada_ou_de_outro_metodo() {
    let f = fakes();
    let url = block_on(f.state.storage.presign_get("a/b.pdf", 300))
        .expect("get")
        .url;
    let app = App::new(f.state.clone());

    let adulterada = url.replace("a/b.pdf", "a/c.pdf");
    assert_eq!(
        enviar(&app, requisicao(Method::Get, &adulterada)).status,
        403
    );
    assert_eq!(enviar(&app, requisicao(Method::Put, &url)).status, 403);
    assert_eq!(
        enviar(
            &app,
            HttpRequest::new(Method::Get, "/api/_local-storage/a/b.pdf")
        )
        .status,
        403
    );
    // Assinatura válida, objeto ausente.
    assert_eq!(enviar(&app, requisicao(Method::Get, &url)).status, 404);

    f.clock.advance(Duration::seconds(301));
    assert_eq!(enviar(&app, requisicao(Method::Get, &url)).status, 403);
}

#[test]
fn upload_recusa_tipo_e_tamanho() {
    let f = fakes();
    assert_eq!(upload(&f, "x.pdf", b"abc", "image/png").status, 422);
    assert_eq!(
        upload(&f, "x.pdf", &vec![0; 100_001], "application/pdf").status,
        413
    );
    assert!(f.storage.objetos.borrow().is_empty());
    f.storage.indisponivel.set(true);
    assert_eq!(upload(&f, "x.pdf", b"abc", "application/pdf").status, 500);
}

#[test]
fn chaves_e_tipos_invalidos() {
    let f = fakes();
    for chave in ["", "/abs", "a/../b", "a b", &"x".repeat(256)] {
        assert!(!chave_valida(chave), "{chave}");
        assert_eq!(
            block_on(f.state.storage.presign_get(chave, 60)),
            Err(StorageError::InvalidKey)
        );
    }
    for tipo in ["", "text/html; charset=utf-8"] {
        let erro = block_on(f.state.storage.presign_put("a", tipo, 1, 60));
        assert_eq!(erro, Err(StorageError::InvalidKey));
    }
    let url = block_on(f.state.storage.presign_put("a", "image/svg+xml", 1, 60))
        .expect("url")
        .url;
    assert!(url.contains("ct=image%2Fsvg%2Bxml"));

    let adapter = f.state.local_storage.as_ref().expect("local");
    let dados = Assinado {
        method: "GET",
        key: "a",
        expires: i64::MAX,
        max_bytes: 0,
        content_type: "",
    };
    for assinatura in ["", "abc", "zz", "é0", "00"] {
        assert!(!adapter.verificar(&dados, assinatura), "{assinatura}");
    }
}

#[test]
fn head_list_delete_delegam_ao_armazenamento() {
    let f = fakes();
    block_on(f.storage.put("p/1", "image/png", vec![1])).expect("put");
    let storage = &f.state.storage;
    assert_eq!(
        block_on(storage.head("p/1"))
            .expect("head")
            .expect("meta")
            .size,
        1
    );
    assert!(block_on(storage.head("p/2")).expect("head").is_none());
    assert_eq!(block_on(storage.list("p/")).expect("list").len(), 1);
    block_on(storage.delete("p/1")).expect("delete");
    assert!(block_on(storage.list("p/")).expect("list").is_empty());

    f.storage.indisponivel.set(true);
    assert!(block_on(storage.list("p/")).is_err());
    assert!(block_on(storage.delete("p/1")).is_err());
}

#[test]
fn rota_local_so_existe_em_dev_com_storage_local() {
    let mut f = fakes();
    let url = block_on(f.state.storage.presign_get("a", 300))
        .expect("get")
        .url;
    f.state.config.app_env = "prod".into();
    f.state.config.dev_auth = None;
    assert_eq!(
        enviar(&App::new(f.state.clone()), requisicao(Method::Get, &url)).status,
        404
    );

    // Adapter removido depois de montar as rotas.
    let f = fakes();
    let mut app = App::new(f.state.clone());
    app.state.local_storage = None;
    assert_eq!(enviar(&app, requisicao(Method::Get, &url)).status, 404);
}

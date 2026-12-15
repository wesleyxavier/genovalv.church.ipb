use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize)]
pub struct UsuarioDev {
    pub id: String,
    pub nome_exibicao: String,
    pub perfil: String,
}

#[derive(Debug, Deserialize)]
pub struct CriarConviteDto {
    pub membro_id: String,
}

#[derive(Debug, Deserialize)]
pub struct AceitarConviteDto {
    pub token: String,
}

#[derive(Debug, Deserialize)]
pub struct SolicitarLinkDto {
    pub email: String,
}

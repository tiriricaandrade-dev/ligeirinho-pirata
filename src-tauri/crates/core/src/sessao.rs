//! Sessão com que o jogo é iniciado.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Sessao {
    pub nome: String,
    /// UUID sem hífens, como o Minecraft espera.
    pub uuid: String,
    pub token: String,
    /// `msa` para contas Microsoft, `legacy` para contas offline.
    pub tipo: String,
    pub xuid: Option<String>,
    /// Aberta sem renovar o token vencido ou conta offline:
    /// o mundo local e servidores piratas funcionam.
    #[serde(default)]
    pub offline: bool,
}

impl Sessao {
    /// Cria uma sessão offline (pirata) a partir de qualquer nickname.
    pub fn offline(nome: &str) -> Self {
        // Mesmo UUID que um servidor offline daria: MD5 de "OfflinePlayer:<nome>", versão 3.
        use md5::{Digest, Md5};
        let hash: [u8; 16] = Md5::digest(format!("OfflinePlayer:{nome}")).into();
        let uuid = uuid::Builder::from_md5_bytes(hash).into_uuid();
        Self {
            nome: nome.into(),
            uuid: uuid.simple().to_string(),
            token: "0".into(),
            tipo: "legacy".into(),
            xuid: None,
            offline: true,
        }
    }
}
//! Verificação do domínio do e-mail pelo DNS (registros MX), com detecção do provedor.

use hickory_resolver::TokioResolver;
use hickory_resolver::net::{DnsError, NetError};
use hickory_resolver::proto::op::ResponseCode;
use hickory_resolver::proto::rr::{RData, RecordType};

use crate::email::{DomainCheck, DomainVerifier};

/// Provedor de e-mail pelo nome do servidor MX.
pub fn provider_from_mx(hosts: &[String]) -> &'static str {
    const KNOWN: &[(&str, &str)] = &[
        ("google.com", "GoogleWorkspace"),
        ("googlemail.com", "GoogleWorkspace"),
        ("outlook.com", "Microsoft365"),
        ("protection.outlook.com", "Microsoft365"),
        ("hotmail.com", "Microsoft365"),
        ("zoho.com", "Zoho"),
        ("zohomail.com", "Zoho"),
        ("titan.email", "Titan"),
        ("hostinger.com", "Hostinger"),
        ("locaweb.com.br", "Locaweb"),
        ("uol.com.br", "UOL"),
        ("kinghost.net", "KingHost"),
        ("hostgator.com.br", "HostGator"),
        ("yahoodns.net", "Yahoo"),
        ("icloud.com", "iCloud"),
        ("protonmail.ch", "Proton"),
    ];
    for h in hosts {
        let h = h.trim_end_matches('.').to_lowercase();
        if let Some((_, p)) = KNOWN
            .iter()
            .find(|(s, _)| h == *s || h.ends_with(&format!(".{s}")))
        {
            return p;
        }
    }
    if hosts.is_empty() { "" } else { "Other" }
}

/// Verificador real, pelo resolvedor do sistema.
pub struct DnsVerifier {
    resolver: TokioResolver,
}

impl DnsVerifier {
    pub fn system() -> Result<Self, String> {
        let resolver = TokioResolver::builder_tokio()
            .map_err(|e| e.to_string())?
            .build()
            .map_err(|e| e.to_string())?;
        Ok(Self { resolver })
    }
}

enum Answer {
    Records(Vec<RData>),
    NoRecords,
    NxDomain,
    Failed(String),
}

impl DnsVerifier {
    async fn ask(&self, name: &str, kind: RecordType) -> Answer {
        match self.resolver.lookup(name, kind).await {
            Ok(l) => Answer::Records(l.answers().iter().map(|r| r.data.clone()).collect()),
            Err(NetError::Dns(DnsError::NoRecordsFound(n)))
                if n.response_code == ResponseCode::NXDomain =>
            {
                Answer::NxDomain
            }
            Err(NetError::Dns(DnsError::NoRecordsFound(_))) => Answer::NoRecords,
            Err(e) => Answer::Failed(e.to_string()),
        }
    }
}

impl DomainVerifier for DnsVerifier {
    async fn verify(&self, domain: &str) -> DomainCheck {
        let fqdn = format!("{}.", domain.trim_end_matches('.'));
        match self.ask(&fqdn, RecordType::MX).await {
            Answer::Records(data) => {
                let mut mx: Vec<(u16, String)> = data
                    .iter()
                    .filter_map(|d| match d {
                        RData::MX(m) => Some((
                            m.preference,
                            m.exchange.to_ascii().trim_end_matches('.').to_lowercase(),
                        )),
                        _ => None,
                    })
                    .collect();
                mx.sort();
                // "MX 0 ." (RFC 7505): o domínio declara que não recebe e-mail.
                if mx.len() == 1 && mx[0].1.is_empty() {
                    return DomainCheck {
                        definitive_invalid: true,
                        reason: "NullMX".into(),
                        ..Default::default()
                    };
                }
                let hosts: Vec<String> = mx
                    .into_iter()
                    .map(|(_, h)| h)
                    .filter(|h| !h.is_empty())
                    .collect();
                if hosts.is_empty() {
                    return self.implicit(&fqdn).await;
                }
                DomainCheck {
                    accepts_mail: true,
                    reason: "MX".into(),
                    provider: provider_from_mx(&hosts).into(),
                    mx_hosts: hosts,
                    ..Default::default()
                }
            }
            Answer::NxDomain => DomainCheck {
                definitive_invalid: true,
                reason: "NXDomain".into(),
                ..Default::default()
            },
            Answer::NoRecords => self.implicit(&fqdn).await,
            Answer::Failed(e) => DomainCheck {
                operational_failure: true,
                reason: format!("DnsFailure: {e}"),
                ..Default::default()
            },
        }
    }
}

impl DnsVerifier {
    /// Sem MX: o e-mail vai para o A/AAAA do domínio (MX implícito), o que raramente funciona.
    async fn implicit(&self, fqdn: &str) -> DomainCheck {
        for kind in [RecordType::A, RecordType::AAAA] {
            match self.ask(fqdn, kind).await {
                Answer::Records(r) if !r.is_empty() => {
                    return DomainCheck {
                        reason: "ImplicitMX".into(),
                        ..Default::default()
                    };
                }
                Answer::NxDomain => {
                    return DomainCheck {
                        definitive_invalid: true,
                        reason: "NXDomain".into(),
                        ..Default::default()
                    };
                }
                Answer::Failed(e) => {
                    return DomainCheck {
                        operational_failure: true,
                        reason: format!("DnsFailure: {e}"),
                        ..Default::default()
                    };
                }
                _ => {}
            }
        }
        DomainCheck {
            definitive_invalid: true,
            reason: "NoMailRecords".into(),
            ..Default::default()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn provedor_pelo_mx() {
        assert_eq!(
            provider_from_mx(&["aspmx.l.google.com.".into()]),
            "GoogleWorkspace"
        );
        assert_eq!(
            provider_from_mx(&["padaria-com-br.mail.protection.outlook.com".into()]),
            "Microsoft365"
        );
        assert_eq!(provider_from_mx(&["mx.padaria.com.br".into()]), "Other");
        assert_eq!(provider_from_mx(&[]), "");
    }
}

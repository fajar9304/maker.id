use crate::DomainError;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProductCategory {
    Exhaust,
    Engraving,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PackagingType {
    Plain,
    MakerBranded,
    CustomBranded,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TicketStatus {
    AwaitingVendor,
    Proofing,
    InProduction,
    QcPending,
    ReadyToShip,
    Shipped,
    Completed,
    Disputed,
    Cancelled,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TicketEvent {
    StartProofing,
    StartDirectProduction,
    ApproveProofing,
    SubmitForQc,
    MarkReadyToShip,
    Ship,
    Complete,
    OpenDispute,
    ResolveRemake,
    ResolveRefund,
    ResolveVendorPayout,
}

/// Mesin status tiket produksi backstage; menolak skip QC atau transisi ilegal.
pub fn transition_ticket(
    from: TicketStatus,
    event: TicketEvent,
    has_qc_media: bool,
) -> Result<TicketStatus, DomainError> {
    use TicketEvent::*;
    use TicketStatus::*;

    match (from, event) {
        (AwaitingVendor, StartProofing) => Ok(Proofing),
        (AwaitingVendor, StartDirectProduction) => Ok(InProduction),
        (Proofing, ApproveProofing) => Ok(InProduction),
        (InProduction, SubmitForQc) => Ok(QcPending),
        (QcPending, MarkReadyToShip) => {
            if !has_qc_media {
                return Err(DomainError::QcMediaRequired);
            }
            Ok(ReadyToShip)
        }
        (ReadyToShip, Ship) => Ok(Shipped),
        (Shipped, Complete) => Ok(Completed),
        (Shipped, OpenDispute) => Ok(Disputed),
        (Disputed, ResolveRemake) => Ok(InProduction),
        (Disputed, ResolveRefund) | (AwaitingVendor, ResolveRefund) => Ok(Cancelled),
        (Disputed, ResolveVendorPayout) => Ok(Completed),
        _ => Err(DomainError::InvalidTicketTransition { from, event }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blocks_ready_to_ship_without_qc_media() {
        let err = transition_ticket(TicketStatus::QcPending, TicketEvent::MarkReadyToShip, false)
            .unwrap_err();
        assert_eq!(err, DomainError::QcMediaRequired);

        let ok =
            transition_ticket(TicketStatus::QcPending, TicketEvent::MarkReadyToShip, true).unwrap();
        assert_eq!(ok, TicketStatus::ReadyToShip);
    }

    #[test]
    fn enforces_proofing_approval_before_production() {
        let err =
            transition_ticket(TicketStatus::Proofing, TicketEvent::SubmitForQc, false).unwrap_err();
        assert!(matches!(err, DomainError::InvalidTicketTransition { .. }));

        let prod =
            transition_ticket(TicketStatus::Proofing, TicketEvent::ApproveProofing, false).unwrap();
        assert_eq!(prod, TicketStatus::InProduction);
    }
}

//! Genesis Chapter 23: Sarah's Death and the Purchase of Machpelah.
//!
//! Models Abraham's refusal of a revocable gift and his legally witnessed
//! purchase of the field and cave of Machpelah for 400 shekels of merchant
//! silver—establishing the first permanent title deed in Canaan.

pub const CHAPTER: u8 = 23;
pub const TITLE: &str = "Sarah's Death and the Cave of Machpelah";
pub const PATTERN: &str = "Linear Silver Transfer & First Witnessed Title Deed in Canaan";
pub const SARAH_LIFESPAN_YEARS: u8 = 127;
pub const MACHPELAH_PRICE_SHEKELS: u32 = 400;

/// Linear silver payment (non-`Copy`) weighed out in current merchant money.
#[derive(Debug, PartialEq, Eq)]
pub struct MerchantSilver {
    pub shekels: u32,
    pub current_with_merchant: bool,
}

#[derive(Debug, PartialEq, Eq)]
pub struct UnconveyedField {
    pub seller: &'static str,
    pub location: &'static str,
    pub asking_price_shekels: u32,
}

#[derive(Debug, PartialEq, Eq)]
pub struct TitleDeed {
    pub owner: &'static str,
    pub location: &'static str,
    pub includes_cave: bool,
    pub includes_border_trees: bool,
    pub witness_count: usize,
    pub buried_within: Option<&'static str>,
}

#[derive(Debug, PartialEq, Eq)]
pub struct SellerReceipt {
    pub seller: &'static str,
    pub silver_received: MerchantSilver,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConveyanceError {
    NotCurrentMerchantSilver,
    IncorrectShekelWeight,
    MissingCityGateWitnesses,
}

/// Transfers linear silver ownership to Ephron before city-gate witnesses,
/// minting an indisputable permanent `TitleDeed` for Abraham (Genesis 23:16-18).
pub fn purchase_machpelah(
    field: UnconveyedField,
    payment: MerchantSilver,
    witnesses: &[&'static str],
) -> Result<(TitleDeed, SellerReceipt), ConveyanceError> {
    if !payment.current_with_merchant {
        return Err(ConveyanceError::NotCurrentMerchantSilver);
    }
    if payment.shekels != field.asking_price_shekels {
        return Err(ConveyanceError::IncorrectShekelWeight);
    }
    if witnesses.is_empty() {
        return Err(ConveyanceError::MissingCityGateWitnesses);
    }
    let deed = TitleDeed {
        owner: "Abraham",
        location: field.location,
        includes_cave: true,
        includes_border_trees: true,
        witness_count: witnesses.len(),
        buried_within: None,
    };
    Ok((
        deed,
        SellerReceipt {
            seller: field.seller,
            silver_received: payment,
        },
    ))
}

impl TitleDeed {
    pub fn bury_sarah(&mut self, age_at_death: u8) -> Result<(), &'static str> {
        if age_at_death != SARAH_LIFESPAN_YEARS {
            return Err("Sarah lived an hundred and seven and twenty years");
        }
        self.buried_within = Some("Sarah");
        Ok(())
    }
}

pub fn execute() -> bool {
    let field = UnconveyedField {
        seller: "Ephron the Hittite",
        location: "Field and Cave of Machpelah before Mamre (Hebron)",
        asking_price_shekels: MACHPELAH_PRICE_SHEKELS,
    };
    let payment = MerchantSilver {
        shekels: MACHPELAH_PRICE_SHEKELS,
        current_with_merchant: true,
    };
    let witnesses = ["Sons of Heth", "Elders at the Gate of Kirjath-arba"];
    let Ok((mut deed, receipt)) = purchase_machpelah(field, payment, &witnesses) else {
        return false;
    };

    deed.bury_sarah(SARAH_LIFESPAN_YEARS).is_ok()
        && deed.owner == "Abraham"
        && deed.location.contains("Machpelah")
        && deed.includes_cave
        && deed.includes_border_trees
        && deed.witness_count == 2
        && deed.buried_within == Some("Sarah")
        && receipt.seller == "Ephron the Hittite"
        && receipt.silver_received.shekels == MACHPELAH_PRICE_SHEKELS
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn full_price_witnessed_deed_and_burial_succeed() {
        assert!(execute());
    }

    #[test]
    fn underpayment_and_missing_witnesses_rejected() {
        let mk_field = || UnconveyedField {
            seller: "Ephron the Hittite",
            location: "Machpelah",
            asking_price_shekels: MACHPELAH_PRICE_SHEKELS,
        };
        assert_eq!(
            purchase_machpelah(
                mk_field(),
                MerchantSilver {
                    shekels: 300,
                    current_with_merchant: true
                },
                &["Heth"]
            ),
            Err(ConveyanceError::IncorrectShekelWeight)
        );
        assert_eq!(
            purchase_machpelah(
                mk_field(),
                MerchantSilver {
                    shekels: 400,
                    current_with_merchant: true
                },
                &[]
            ),
            Err(ConveyanceError::MissingCityGateWitnesses)
        );
    }
}

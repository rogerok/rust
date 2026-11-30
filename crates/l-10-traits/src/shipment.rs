pub trait Shipment {
    fn label(&self) -> String;
    fn weight_grams(&self) -> u32;

    fn manifest_line(&self) -> String {
        format!("{} ({} г)", self.label(), self.weight_grams())
    }
}

pub struct Letter {
    pub recipient: String,
}
impl Shipment for Letter {
    fn label(&self) -> String {
        format!("письмо: {}", self.recipient)
    }

    fn weight_grams(&self) -> u32 {
        20
    }
}
pub struct Parcel {
    pub recipient: String,
    pub weight_grams: u32,
}

impl Shipment for Parcel {
    fn label(&self) -> String {
        format!("посылка: {}", self.recipient)
    }

    fn weight_grams(&self) -> u32 {
        self.weight_grams
    }
}

pub fn total_weight<T: Shipment>(items: &[T]) -> u32 {
    items.iter().map(|item| item.weight_grams()).sum()
}

use crate::utils::FormatNumber;

const USD: FormatNumber = FormatNumber::new(10).group(3, b',').decimals(2).prefix("USD ");
const USD_SYMBOL: FormatNumber = FormatNumber::new(10).group(3, b',').decimals(2).prefix("$ ");
const EUR: FormatNumber = FormatNumber::new(10).group(3, b',').decimals(2).prefix("EUR ");
const EUR_SYMBOL: FormatNumber = FormatNumber::new(10).group(3, b',').decimals(2).prefix("€ ");
const GBP: FormatNumber = FormatNumber::new(10).group(3, b',').decimals(2).prefix("GBP ");
const GBP_SYMBOL: FormatNumber = FormatNumber::new(10).group(3, b',').decimals(2).prefix("£ ");
const YEN: FormatNumber = FormatNumber::new(10).group(3, b',').decimals(2).prefix("YEN ");
const YEM_SYMBOL: FormatNumber = FormatNumber::new(10).group(3, b',').decimals(2).prefix("¥ ");
const BTC: FormatNumber = FormatNumber::new(10).group(3, b',').decimals(2).prefix("BTC ");
const BTC_SYMBOL: FormatNumber = FormatNumber::new(10).group(3, b',').decimals(2).prefix("₿ ");
const XNO: FormatNumber = FormatNumber::new(10).group(3, b',').decimals(2).prefix("XNO ");
const XNO_SYMBOL: FormatNumber = FormatNumber::new(10).group(3, b',').decimals(2).prefix("Ӿ ");
const RON: FormatNumber = FormatNumber::new(10).group(3, b',').decimals(2).prefix("RON ");



#[derive(Copy, Clone, Eq, PartialEq)]
/// Currency and symbol used when rendering a monetary list-item value.
///
/// Each variant selects a prefix such as `USD`, `$`, `EUR`, or `₿`.
pub enum CurrencyFormat {
    /// US dollars with a `USD` prefix, for example `USD 12.50`.
    USD,
    /// US dollars with `$`, for example `$ 12.50`.
    USDSymbol,
    /// Euros with a `EUR` prefix, for example `EUR 12.50`.
    EUR,
    /// Euros with `€`, for example `€ 12.50`.
    EURSymbol,
    /// Pounds sterling with a `GBP` prefix, for example `GBP 12.50`.
    GBP,
    /// Pounds sterling with `£`, for example `£ 12.50`.
    GBPSymbol,
    /// Yen with a `YEN` prefix, for example `YEN 12.50`.
    YEN,
    /// Yen with `¥`, for example `¥ 12.50`.
    YENSymbol,
    /// Bitcoin with a `BTC` prefix, for example `BTC 12.50`.
    Bitcoin,
    /// Bitcoin with `₿`, for example `₿ 12.50`.
    BitcoinSymbol,
    /// Nano with an `XNO` prefix, for example `XNO 12.50`.
    Nano,
    /// Nano with `Ӿ` (U+04FE, the Nano sign), for example `Ӿ 12.50`.
    NanoSymbol,
    /// Romanian lei with a `RON` prefix, for example `RON 12.50`.
    RON,    
}

impl CurrencyFormat {
    pub(crate) const NUMERIC_FORMAT: FormatNumber = FormatNumber::new(10).group(3, b',').decimals(2);
    pub(crate) const fn name(&self)->(&'static str, usize){
        match self {
            CurrencyFormat::USD => ("USD", 3),
            CurrencyFormat::USDSymbol => ("$", 1),
            CurrencyFormat::EUR => ("EUR", 3),
            CurrencyFormat::EURSymbol => ("€", 1),
            CurrencyFormat::GBP => ("GBP", 3),
            CurrencyFormat::GBPSymbol => ("£", 1),
            CurrencyFormat::YEN => ("YEN", 3),
            CurrencyFormat::YENSymbol => ("¥", 1),
            CurrencyFormat::Bitcoin => ("BTC", 3),
            CurrencyFormat::BitcoinSymbol => ("₿", 1),
            CurrencyFormat::Nano => ("XNO", 3),
            CurrencyFormat::NanoSymbol => ("Ӿ", 1),
            CurrencyFormat::RON => ("RON", 3),            
        }
    }
    pub(crate) const fn formatter(&self) -> &'static FormatNumber {
        match self {
            CurrencyFormat::USD => &USD,
            CurrencyFormat::USDSymbol => &USD_SYMBOL,
            CurrencyFormat::EUR => &EUR,
            CurrencyFormat::EURSymbol => &EUR_SYMBOL,
            CurrencyFormat::GBP => &GBP,
            CurrencyFormat::GBPSymbol => &GBP_SYMBOL,
            CurrencyFormat::YEN => &YEN,
            CurrencyFormat::YENSymbol => &YEM_SYMBOL,
            CurrencyFormat::Bitcoin => &BTC,
            CurrencyFormat::BitcoinSymbol => &BTC_SYMBOL,
            CurrencyFormat::Nano => &XNO,
            CurrencyFormat::NanoSymbol => &XNO_SYMBOL,
            CurrencyFormat::RON => &RON,
        }
    }
}


#[cfg(test)]
mod tests {
    use super::CurrencyFormat;

    #[test]
    fn nano_prefixes() {
        assert_eq!(CurrencyFormat::Nano.name(), ("XNO", 3));
        assert_eq!(CurrencyFormat::NanoSymbol.name(), ("Ӿ", 1));
        let mut output: [u8; 48] = [0; 48];
        assert_eq!(CurrencyFormat::Nano.formatter().write_float(1234.5, &mut output), Some("XNO 1,234.50"));
        let mut output: [u8; 48] = [0; 48];
        assert_eq!(CurrencyFormat::NanoSymbol.formatter().write_float(1234.5, &mut output), Some("Ӿ 1,234.50"));
    }
}

// SPDX-FileCopyrightText: 2021-2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::ops::Range;

use iso_currency::Currency;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Price {
    pub currency_code: String,
    pub currency_symbol: String,
    pub range: Range<f32>,
    pub user_representation: String
}

impl Price {
    pub fn default() -> Price {
        Price::new(
            Currency::USD,
            0.0..f32::INFINITY,
            "USD 0+"
        )
    }

    fn new(
        currency: Currency,
        range: Range<f32>,
        user_representation: impl Into<String>
    ) -> Price {
        Price {
            currency_code: currency.code().to_string(),
            currency_symbol: currency.symbol().to_string(),
            range,
            user_representation: user_representation.into()
        }
    }

    /// Scans a price string, returns a DownloadOption::Paid (or DownloadOption::Free if the price is exactly 0).
    /// Valid price strings look like this: "EUR 4+", "3 USD", "1-9 CAN", etc.
    pub fn new_from_price_string(input: &str) -> Result<Price, String> {
        let parse_price = |currency: Currency, amount: &str| {
            if let Some(amount_min_str) = amount.strip_suffix('+') {
                if let Ok(amount_min) = amount_min_str.parse::<f32>() {
                    let price = Price::new(
                        currency,
                        amount_min..f32::INFINITY,
                        input
                    );

                    return Ok(price);
                } else {
                    return Err(String::from("Malformed minimum price"));
                }
            }

            let mut split_by_dash = amount.split('-');

            if let Ok(amount_parsed) = split_by_dash.next().unwrap().parse::<f32>() {
                if let Some(max_amount) = split_by_dash.next() {
                    if split_by_dash.next().is_none() {
                        if let Ok(max_amount_parsed) = max_amount.parse::<f32>() {
                            if amount_parsed <= max_amount_parsed {
                                let price = Price::new(
                                    currency,
                                    amount_parsed..max_amount_parsed,
                                    input
                                );

                                return Ok(price);
                            } else {
                                return Err(String::from("Minimum price can not be higher than maximum price"));
                            }
                        } else {
                            return Err(String::from("Malformed maximum price"));
                        }
                    }
                } else {
                    let price = Price::new(
                        currency,
                        amount_parsed..amount_parsed,
                        input
                    );

                    return Ok(price);
                }
            }

            Err(String::from("Malformed price"))
        };

        let mut split_by_whitespace = input.split_ascii_whitespace();

        if let Some(first_token) = split_by_whitespace.next() {
            if let Some(second_token) = split_by_whitespace.next() {
                if split_by_whitespace.next().is_none() {
                    if let Some(currency) = Currency::from_code(first_token) {
                        return parse_price(currency, second_token);
                    } else if let Some(currency) = Currency::from_code(second_token) {
                        return parse_price(currency, first_token);
                    } else {
                        return Err(String::from("Currency code not recognized"));
                    }
                }
            }
        }

        Err(String::from("Price format must consist of two tokens"))
    }

    pub fn serialized(&self) -> String {
        let currency_code = &self.currency_code;
        let range_end = &self.range.end;
        let range_start = &self.range.start;

        format!("{currency_code} {range_start}-{range_end}")
    }
}

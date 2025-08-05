use crate::{errors::AttestationError, types::RawReport};

pub fn get_raw_quote(report: RawReport) -> Result<Vec<u8>, AttestationError> {
    let report_data = tdx_attest_rs::tdx_report_data_t {
        d: report.to_bytes(),
    };

    let mut tdx_report = tdx_attest_rs::tdx_report_t { d: [0; 1024usize] };
    let result = tdx_attest_rs::tdx_att_get_report(Some(&report_data), &mut tdx_report);
    if result != tdx_attest_rs::tdx_attest_error_t::TDX_ATTEST_SUCCESS {
        return Err(AttestationError::Ioctl("get report fail".to_string()));
    }
    tracing::debug!("tdx report {:?}", tdx_report.d);

    let mut selected_att_key_id = tdx_attest_rs::tdx_uuid_t { d: [0; 16usize] };
    let (result, opt_quote) = tdx_attest_rs::tdx_att_get_quote(
        Some(&report_data),
        None,
        Some(&mut selected_att_key_id),
        0,
    );
    if result != tdx_attest_rs::tdx_attest_error_t::TDX_ATTEST_SUCCESS {
        return Err(AttestationError::Ioctl("get quote fail".to_string()));
    }

    let Some(quote) = opt_quote else {
        return Err(AttestationError::Ioctl("get quote fail, none".to_string()));
    };
    tracing::info!("successfully get the td quote.");
    tracing::debug!("tdx quote {:?}", quote);

    Ok(quote)
}

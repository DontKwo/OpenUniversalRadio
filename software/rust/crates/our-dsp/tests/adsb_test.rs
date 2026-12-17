use our_dsp::{
    decode_adsb_frame_bytes, decode_adsb_iq, encode_adsb_frame_iq, finalize_df17_crc,
    modes_crc24_remainder, write_sigmf, SigMfCapture, SigMfGlobal, SigMfMeta,
};

#[test]
fn decodes_real_modes_df17_callsign_and_sigmf_iq_stream() {
    // Public real-world DF17 Mode S Extended Squitter vector for ICAO 4840D6 (KLM1023).
    let klm_frame: [u8; 14] = [
        0x8D, 0x48, 0x40, 0xD6, 0x20, 0x2C, 0xC3, 0x71, 0xC3, 0x2C, 0xE0, 0x57, 0x60, 0x98,
    ];
    assert_eq!(modes_crc24_remainder(&klm_frame), 0);
    let parsed = decode_adsb_frame_bytes(&klm_frame, 0, 18.0).expect("valid DF17 frame");
    assert_eq!(parsed.icao_hex, "4840D6");
    assert_eq!(parsed.callsign.as_deref(), Some("KLM1023"));

    // Build a second valid DF17 airborne position frame (ICAO 40621D, 38,000 ft, SF Bay CPR).
    let alt_frame = finalize_df17_crc([
        0x8D, 0x40, 0x62, 0x1D, 0x58, 0xC3, 0x82, 0xD6, 0x90, 0xC8, 0xAC,
    ]);
    assert_eq!(modes_crc24_remainder(&alt_frame), 0);

    // Modulate both frames onto 2.0 MS/s IQ separated by quiet samples and write to SigMF.
    let mut iq = vec![[0.01_f32, 0.0_f32]; 60];
    iq.extend(encode_adsb_frame_iq(&klm_frame, 2_000_000.0, 0.85));
    iq.extend(vec![[0.005_f32, 0.0_f32]; 80]);
    iq.extend(encode_adsb_frame_iq(&alt_frame, 2_000_000.0, 0.85));
    iq.extend(vec![[0.005_f32, 0.0_f32]; 40]);

    let temp_dir = tempfile::tempdir().expect("tempdir");
    let meta = SigMfMeta {
        global: SigMfGlobal {
            datatype: "cf32_le".into(),
            sample_rate: 2_000_000.0,
            version: "1.0.0".into(),
            description: "1090 MHz Mode S sample".into(),
            author: "our-dsp-test".into(),
        },
        captures: vec![SigMfCapture {
            sample_start: 0,
            frequency: 1_090_000_000.0,
            datetime: "2026-12-17T00:00:00Z".into(),
        }],
        annotations: vec![],
    };
    let (meta_path, _) = write_sigmf(temp_dir.path(), "adsb_1090_sample", &meta, &iq).expect("sigmf");
    let (loaded_meta, loaded_iq) = our_dsp::read_sigmf(&meta_path).expect("read sigmf");

    let decoded = decode_adsb_iq(&loaded_iq, loaded_meta.global.sample_rate, None, None);
    assert_eq!(decoded.len(), 2);
    assert_eq!(decoded[0].icao_hex, "4840D6");
    assert_eq!(decoded[0].callsign.as_deref(), Some("KLM1023"));
    assert_eq!(decoded[1].icao_hex, "40621D");
    assert_eq!(decoded[1].altitude_ft, Some(38_000));
}

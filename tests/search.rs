use afterword::models::Meeting;
use afterword::testing;

#[test]
fn search_finds_transcript_lines_case_insensitively_newest_meeting_first() {
    let hits = Meeting::search(&testing::fixtures("meetings"), "INVOICE", 10).unwrap();

    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].meeting_id, "1800000000000-11111");
    assert_eq!(hits[0].start_ms, 0);
    assert_eq!(hits[0].text, "Can you send the invoice report by Friday?");
}

#[test]
fn search_reads_hindi_and_ignores_one_letter_queries() {
    let fixtures = testing::fixtures("meetings");

    assert_eq!(
        Meeting::search(&fixtures, "बताओ", 10).unwrap()[0].meeting_id,
        "wispr-aaaa-bbbb"
    );
    assert!(Meeting::search(&fixtures, " a ", 10).unwrap().is_empty());
}

#[test]
fn search_stops_at_the_limit() {
    let hits = Meeting::search(&testing::fixtures("meetings"), "re", 2).unwrap();

    assert_eq!(hits.len(), 2);
}

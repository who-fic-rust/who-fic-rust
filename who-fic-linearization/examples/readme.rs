use who_fic_linearization::LinearizationReader;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let tsv = "\u{feff}Foundation URI\tLinearization (release) URI\tCode\tBlockId\tTitle\tClassKind\tDepthInKind\tIsResidual\tPrimaryLocation\tChapterNo\tBrowserLink\tisLeaf\tnoOfNonResidualChildren\tVersion:x\n\
               http://id.who.int/icd/entity/900000003\thttp://id.who.int/icd/release/11/beta/mms/900000003\t1A00\t\t\"- - - Example category\"\tcategory\t1\tFalse\tTrue\t01\t\"link\"\tTrue\t0\n";

    for result in LinearizationReader::from_str(tsv) {
        let row = result?;
        assert_eq!(row.code(), Some("1A00"));
        assert_eq!(row.title(), "Example category");
    }

    println!("ok");
    Ok(())
}

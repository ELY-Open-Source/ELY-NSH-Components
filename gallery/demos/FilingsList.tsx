import { View } from "nsh";
import { FilingsList } from "ely/finance";
import { sample } from "../samples/finance";

/** 0427 FilingsList: regulatory filings as documents with size and date, the form types filtered on chips; a press opens one. */
export function Demo() {
  return (
    <View class="gap-6">
      <FilingsList filings={sample.filings} sizes={[4.2e6, 1.1e6, 3.8e5, 2.4e5]} dates={sample.filing_dates} />
      <FilingsList filings={sample.filings} sizes={[4.2e6, 1.1e6, 3.8e5, 2.4e5]} dates={sample.filing_dates} variant="compact" />
    </View>
  );
}

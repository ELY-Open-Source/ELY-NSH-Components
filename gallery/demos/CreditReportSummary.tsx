import { View } from "nsh";
import { CreditReportSummary } from "ely/banking";
import { sample } from "../samples/banking";

/** 0556 CreditReportSummary: a credit report at a glance: accounts, utilisation, late payments and inquiries in a strip, the score's factors on a radar, the accounts in a table. */
export function Demo() {
  return (
    <View class="gap-6">
      <CreditReportSummary figures={sample.report_figures} factors={[96, 82, 64, 70, 88]} accounts={sample.report_accounts} />
      <CreditReportSummary figures={sample.report_figures} factors={[96, 82, 64, 70, 88]} accounts={sample.report_accounts} variant="outline" />
    </View>
  );
}

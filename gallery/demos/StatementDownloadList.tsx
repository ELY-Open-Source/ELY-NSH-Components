import { View } from "nsh";
import { StatementDownloadList } from "ely/finance";
import { sample } from "../samples/finance";

/** 0462 StatementDownloadList: monthly statements for the month picked, each a file to open or download. */
export function Demo() {
  return (
    <View class="gap-6">
      <StatementDownloadList month="2026-04" files={sample.statements_files} sizes={[241000, 88000, 12400]} dates={sample.statement_dates} />
      <StatementDownloadList month="2026-04" files={sample.statements_files} sizes={[241000, 88000, 12400]} dates={sample.statement_dates} variant="compact" />
    </View>
  );
}

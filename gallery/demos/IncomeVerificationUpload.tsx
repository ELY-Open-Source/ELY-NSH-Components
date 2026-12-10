import { View } from "nsh";
import { IncomeVerificationUpload } from "ely/banking";
import { sample } from "../samples/banking";

/** 0554 IncomeVerificationUpload: proving income: the papers needed listed, files dropped onto a plate, each one's upload tracked with retry and cancel. */
export function Demo() {
  return (
    <View class="gap-6">
      <IncomeVerificationUpload files={sample.income_files} progress={[1, 0.46, 0]} states={[2, 1, 3]} />
      <IncomeVerificationUpload files={sample.income_files} progress={[1, 0.46, 0]} states={[2, 1, 3]} variant="strip" />
    </View>
  );
}

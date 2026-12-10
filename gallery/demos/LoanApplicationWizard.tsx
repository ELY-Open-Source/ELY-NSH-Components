import { View } from "nsh";
import { LoanApplicationWizard } from "ely/banking";

/** 0553 LoanApplicationWizard: applying for a loan in four steps: what it is for, how much and how long, income and work, then a review of the answers and consent. */
export function Demo() {
  return (
    <View class="gap-6">
      <LoanApplicationWizard />
      <LoanApplicationWizard variant="numbered" size="small" />
    </View>
  );
}

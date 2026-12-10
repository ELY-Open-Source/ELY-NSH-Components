import { View } from "nsh";
import { FraudAlertCard } from "ely/banking";
import { sample } from "../samples/banking";

/** 0581 FraudAlertCard: a possible fraud flagged: a lit notification asking whether it was you, the charge's details under it. */
export function Demo() {
  return (
    <View class="gap-6">
      <FraudAlertCard title={sample.fraud_title} time="02:14" details={sample.fraud_details} />
      <FraudAlertCard title={sample.fraud_title} time="02:14" details={sample.fraud_details} variant="ruled" />
    </View>
  );
}

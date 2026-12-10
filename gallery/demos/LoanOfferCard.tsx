import { View } from "nsh";
import { LoanOfferCard } from "ely/banking";
import { sample } from "../samples/banking";

/** 0552 LoanOfferCard: a loan offer: the rate in a segment window, a pre-approved stamp, amount, term and monthly payment listed, taken with the card's key. */
export function Demo() {
  return (
    <View class="gap-6">
      <LoanOfferCard apr="6.49" lender={sample.bank} terms={sample.offer_terms} />
      <LoanOfferCard apr="8.10" lender={sample.bank} terms={sample.offer_terms} variant="ink" />
    </View>
  );
}

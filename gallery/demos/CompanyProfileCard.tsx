import { View } from "nsh";
import { CompanyProfileCard } from "ely/finance";
import { sample } from "../samples/finance";

/** 0418 CompanyProfileCard: a company at a glance: what it does, folded to three lines, its sector, size and headquarters listed and its site linked. */
export function Demo() {
  return (
    <View class="gap-6">
      <CompanyProfileCard name={sample.company} symbol={sample.symbol} about={sample.about} facts={sample.facts} site={sample.site} />
      <CompanyProfileCard name={sample.company} symbol={sample.symbol} about={sample.about} facts={sample.facts} site={sample.site} variant="rail" />
    </View>
  );
}

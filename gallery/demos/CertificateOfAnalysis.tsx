import { View } from "nsh";
import { CertificateOfAnalysis } from "ely/industry";
import { sample } from "../samples/industry";

/** 2255 CertificateOfAnalysis: a certificate of analysis: the product and lot, each test with its specification and result, a code to verify it, and a key to download it. */
export function Demo() {
  return (
    <View class="gap-6">
      <CertificateOfAnalysis product="Resin R-40" lot="L-0420" rows={sample.coa_rows} code="https://coa.example/L-0420" />
      <CertificateOfAnalysis product="Resin R-40" lot="L-0421" rows={sample.coa_rows} code="https://coa.example/L-0421" variant="accent" />
    </View>
  );
}

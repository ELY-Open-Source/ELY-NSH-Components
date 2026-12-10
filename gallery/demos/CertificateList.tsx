import { View } from "nsh";
import { CertificateList } from "ely/devtools";
import { sample } from "../samples/devtools";

/** 1244 CertificateList: TLS certificates: a warning naming how many expire within 30 days, then each domain with its issuer, expiry and days left, and a key to renew it. */
export function Demo() {
  return (
    <View class="gap-6">
      <CertificateList domains={sample.cert_domains} issuers={sample.cert_issuers} expiries={sample.cert_expiries} days={sample.cert_days} />
      <CertificateList domains={sample.cert_domains} issuers={sample.cert_issuers} expiries={sample.cert_expiries} days={sample.cert_days} variant="index" />
    </View>
  );
}

import { View } from "nsh";
import { CertificateWallet } from "ely/gov";
import { sample } from "../samples/gov";

/** 2422 CertificateWallet: the certificate wallet: a field to find one, and the certificates as cards with issuer and expiry, to open. */
export function Demo() {
  return (
    <View class="gap-6">
      <CertificateWallet titles={sample.certificates} issuers={sample.issuers} expires={sample.expiry_dates} />
      <CertificateWallet titles={sample.certificates} issuers={sample.issuers} expires={sample.expiry_dates} variant="masonry" />
    </View>
  );
}

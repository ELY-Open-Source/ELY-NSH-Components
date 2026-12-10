import { View } from "nsh";
import { SsoButtons } from "ely/saas";
import { sample } from "../samples/saas";

/** 1046 SsoButtons: single sign-on: a key per identity provider, then a work email that finds the company's own SAML connection. */
export function Demo() {
  return (
    <View class="gap-6">
      <SsoButtons providers={sample.providers} />
      <SsoButtons providers={sample.providers} variant="primary" size="large" />
    </View>
  );
}

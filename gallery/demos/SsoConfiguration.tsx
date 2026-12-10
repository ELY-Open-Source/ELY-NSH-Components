import { View } from "nsh";
import { SsoConfiguration } from "ely/saas";
import { sample } from "../samples/saas";

/** 1093 SsoConfiguration: connecting a SAML identity provider: the provider, its sign-in URL and issuer, the signing certificate pasted in, the callback URL to give it, and a switch to require SSO. */
export function Demo() {
  return (
    <View class="gap-6">
      <SsoConfiguration providers={sample.providers} callback={sample.callback_url} />
      <SsoConfiguration providers={sample.providers} callback={sample.callback_url} variant="bare" size="large" />
    </View>
  );
}

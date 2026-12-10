import { View } from "nsh";
import { ApiRequestBuilder } from "ely/devtools";
import { sample } from "../samples/devtools";

/** 1216 ApiRequestBuilder: a request to try: the method menu, the URL, a send key that spins while it runs, and a switch between the headers as key and value rows and the body. */
export function Demo() {
  return (
    <View class="gap-6">
      <ApiRequestBuilder url={sample.api_url} headers={sample.api_headers} body={sample.api_body} />
      <ApiRequestBuilder url={sample.api_url} headers={sample.api_headers} body={sample.api_body} loading={true} variant="ink" />
    </View>
  );
}

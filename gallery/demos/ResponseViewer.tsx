import { View } from "nsh";
import { ResponseViewer } from "ely/devtools";
import { sample } from "../samples/devtools";

/** 1217 ResponseViewer: what came back: the status code with its class, the time and size, and a switch between the body as a JSON tree and the headers. */
export function Demo() {
  return (
    <View class="gap-6">
      <ResponseViewer status={200} millis={84} bytes={3120} body={sample.api_response} headers={sample.response_headers} />
      <ResponseViewer status={500} millis={1204} bytes={210} body={sample.api_error} headers={sample.response_headers} variant="text" />
    </View>
  );
}

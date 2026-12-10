import { View } from "nsh";
import { EndpointList } from "ely/devtools";
import { sample } from "../samples/devtools";

/** 1218 EndpointList: an API's endpoints under sticky tag bands: a find field over paths, each endpoint as its method and path, and a count of what matches. */
export function Demo() {
  return (
    <View class="gap-6">
      <EndpointList tags={sample.api_tags} owners={sample.endpoint_tags} methods={sample.endpoint_methods} paths={sample.endpoint_paths} />
      <EndpointList tags={sample.api_tags} owners={sample.endpoint_tags} methods={sample.endpoint_methods} paths={sample.endpoint_paths} variant="rule" />
    </View>
  );
}

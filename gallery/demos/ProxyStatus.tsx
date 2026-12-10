import { View } from "nsh";
import { ProxyStatus } from "ely/video";
import { sample } from "../samples/video";

/** 1428 ProxyStatus: the proxies being made: each clip with its share done, speed and time left, and a switch to edit on proxies. */
export function Demo() {
  return (
    <View class="gap-6">
      <ProxyStatus clips={sample.proxy_clips} progress={sample.proxy_progress} states={sample.proxy_states} rates={sample.proxy_rates} etas={sample.proxy_etas} checked />
      <ProxyStatus clips={sample.proxy_clips} progress={sample.proxy_progress} states={sample.proxy_states} rates={sample.proxy_rates} etas={sample.proxy_etas} variant="summary" />
    </View>
  );
}

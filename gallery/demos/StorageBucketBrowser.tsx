import { View } from "nsh";
import { StorageBucketBrowser } from "ely/devtools";
import { sample } from "../samples/devtools";

/** 1246 StorageBucketBrowser: an object storage bucket: a pick of bucket, how full it is on a lamp bar, an upload key, and the bucket's folders and objects to browse. */
export function Demo() {
  return (
    <View class="gap-6">
      <StorageBucketBrowser buckets={sample.buckets} used={0.42} path={sample.bucket_path} folders={sample.bucket_folders} rows={sample.bucket_rows} />
      <StorageBucketBrowser buckets={sample.buckets} used={0.87} path={sample.bucket_path} folders={sample.bucket_folders} rows={sample.bucket_rows} variant="grid" />
    </View>
  );
}

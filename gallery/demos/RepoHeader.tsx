import { View } from "nsh";
import { RepoHeader } from "ely/devtools";
import { sample } from "../samples/devtools";

/** 1159 RepoHeader: the head of a repository page: its name, whether it is public, the description, the counts of stars, forks, issues and pull requests, and keys to star, fork and copy the clone URL. */
export function Demo() {
  return (
    <View class="gap-6">
      <RepoHeader name={sample.repo} description={sample.repo_about} counts={sample.repo_counts} clone={sample.clone_url} />
      <RepoHeader name={sample.repo} description={sample.repo_about} visibility={1} counts={sample.repo_counts} clone={sample.clone_url} checked={true} variant="ink" />
    </View>
  );
}

import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1183 ArtifactList: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1183" } });
  await measure(app, "1183 ArtifactList mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1183 ARTIFACTLIST");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);

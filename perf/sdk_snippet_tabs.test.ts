import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1222 SdkSnippetTabs: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1222" } });
  await measure(app, "1222 SdkSnippetTabs mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1222 SDKSNIPPETTABS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);

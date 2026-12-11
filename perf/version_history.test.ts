import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2069 VersionHistory: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2069" } });
  await measure(app, "2069 VersionHistory mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2069 VERSIONHISTORY");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);

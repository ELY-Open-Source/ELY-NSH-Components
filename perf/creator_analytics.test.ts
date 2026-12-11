import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2022 CreatorAnalytics: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2022" } });
  await measure(app, "2022 CreatorAnalytics mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2022 CREATORANALYTICS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);

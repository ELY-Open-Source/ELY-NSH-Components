import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2108 PhotoMode: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2108" } });
  await measure(app, "2108 PhotoMode mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2108 PHOTOMODE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);

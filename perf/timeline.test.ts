import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0151 Timeline: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0151" } });
  await measure(app, "0151 Timeline mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0151 TIMELINE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);

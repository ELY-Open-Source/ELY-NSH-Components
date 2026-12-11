import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2270 PpeCheck: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2270" } });
  await measure(app, "2270 PpeCheck mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2270 PPECHECK");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);

import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2475 VmsBoard: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2475" } });
  await measure(app, "2475 VmsBoard mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2475 VMSBOARD");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);

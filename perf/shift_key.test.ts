import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0316 ShiftKey: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0316" } });
  await measure(app, "0316 ShiftKey mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0316 SHIFTKEY");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);

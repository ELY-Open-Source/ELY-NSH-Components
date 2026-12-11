import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1667 MessageReadout: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1667" } });
  await measure(app, "1667 MessageReadout mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1667 MESSAGEREADOUT");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);

import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1845 MessageGroup: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1845" } });
  await measure(app, "1845 MessageGroup mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1845 MESSAGEGROUP");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);

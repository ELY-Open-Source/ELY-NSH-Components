import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1455 RecordTimer: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1455" } });
  await measure(app, "1455 RecordTimer mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1455 RECORDTIMER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);

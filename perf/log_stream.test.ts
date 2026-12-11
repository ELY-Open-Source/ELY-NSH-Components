import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1200 LogStream: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1200" } });
  await measure(app, "1200 LogStream mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1200 LOGSTREAM");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);

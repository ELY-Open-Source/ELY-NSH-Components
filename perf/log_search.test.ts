import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1199 LogSearch: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1199" } });
  await measure(app, "1199 LogSearch mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1199 LOGSEARCH");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);

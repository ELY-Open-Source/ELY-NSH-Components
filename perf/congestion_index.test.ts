import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2473 CongestionIndex: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2473" } });
  await measure(app, "2473 CongestionIndex mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2473 CONGESTIONINDEX");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);

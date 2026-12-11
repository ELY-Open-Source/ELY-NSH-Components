import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0843 CheckInKiosk: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0843" } });
  await measure(app, "0843 CheckInKiosk mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0843 CHECKINKIOSK");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);

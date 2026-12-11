import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0955 BreakoutRooms: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0955" } });
  await measure(app, "0955 BreakoutRooms mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0955 BREAKOUTROOMS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);

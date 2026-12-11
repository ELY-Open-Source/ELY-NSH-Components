import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0866 ShiftHandoff: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0866" } });
  await measure(app, "0866 ShiftHandoff mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0866 SHIFTHANDOFF");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);

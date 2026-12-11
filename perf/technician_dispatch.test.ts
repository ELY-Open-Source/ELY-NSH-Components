import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2214 TechnicianDispatch: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2214" } });
  await measure(app, "2214 TechnicianDispatch mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2214 TECHNICIANDISPATCH");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);

import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0208 AgendaView: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0208" } });
  await measure(app, "0208 AgendaView mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0208 AGENDAVIEW");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);

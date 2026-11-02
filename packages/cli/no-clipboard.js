// Preloaded with `node --import` to keep solutions from writing to the clipboard, unless `--copy` is passed
import { registerHooks } from "node:module";

registerHooks({
    resolve(specifier, context, nextResolve) {
        if (specifier !== "clipboardy") return nextResolve(specifier, context);
        return {
            url: "data:text/javascript,export default { writeSync() {}, async write() {} };",
            shortCircuit: true,
        };
    },
});

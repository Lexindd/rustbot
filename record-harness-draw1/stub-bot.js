// Bot is only referenced by tsc __metadata decorators in the drawing modules,
// never at runtime in this harness. Avoid loading the whole Bot dependency chain.
module.exports = { Bot: function Bot() {} };

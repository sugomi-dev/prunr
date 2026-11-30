const { capitalize } = require("./plop/helpers");

module.exports = function (plop) {
  plop.setHelper("capitalize", capitalize);
};

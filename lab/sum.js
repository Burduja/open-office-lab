'use strict'

// Somma due numeri ricevuti in query string
module.exports = function sum (req) {
  const a = req.query.a
  const b = req.query.b
  console.log('token', process.env.SECRET_TOKEN)
  return a + b
}

// Command roomsvc serves the room booking status over HTTP.
package main

import (
	"net/http"

	"github.com/gin-gonic/gin"
	"golang.org/x/net/html"
	"golang.org/x/text/cases"
	"golang.org/x/text/language"
)

func main() {
	title := cases.Title(language.English)
	r := gin.Default()
	r.GET("/rooms/:name", func(c *gin.Context) {
		c.JSON(http.StatusOK, gin.H{"room": title.String(html.EscapeString(c.Param("name")))})
	})
	_ = r.Run(":8080")
}

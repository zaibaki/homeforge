variable "core_servers" {
  description = "List of core server node IPs and hostnames"
  type = list(object({
    hostname = string
    ip       = string
  }))
  default = [
    { hostname = "core-server-01", ip = "192.168.20.10" }
  ]
}

variable "scraper_nodes" {
  description = "List of legacy scraper nodes"
  type = list(object({
    hostname = string
    ip       = string
  }))
  default = [
    { hostname = "legacy-scraper-01", ip = "192.168.40.10" },
    { hostname = "legacy-scraper-02", ip = "192.168.40.11" }
  ]
}

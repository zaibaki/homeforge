terraform {
  required_version = ">= 1.5.0"
  required_providers {
    local = {
      source  = "hashicorp/local"
      version = "~> 2.5"
    }
  }
}

# Example local inventory and network definition
resource "local_file" "ansible_inventory" {
  content = templatefile("${path.module}/templates/inventory.ini.tftpl", {
    core_servers  = var.core_servers
    scraper_nodes = var.scraper_nodes
  })
  filename = "${path.module}/../ansible/inventory/hosts.ini"
}

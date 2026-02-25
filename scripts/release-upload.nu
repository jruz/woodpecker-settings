#!/usr/bin/env nu

def create-release [tag: string]: nothing -> nothing {
    let headers = [Authorization $"token ($env.CODEBERG_TOKEN)"]
    let repo = $env.CI_REPO
    let check_url = $"https://codeberg.org/api/v1/repos/($repo)/releases/tags/($tag)"
    let exists = try { http get --headers $headers $check_url; true } catch { false }
    if $exists {
        print $"Release ($tag) already exists, skipping creation"
        return
    }
    let url = $"https://codeberg.org/api/v1/repos/($repo)/releases"
    let body = { tag_name: $tag, name: $tag }
    (http post
        --headers $headers
        --content-type application/json
        $url
        $body)
}

def upload [file: path, tag: string]: nothing -> nothing {
    let repo = $env.CI_REPO
    let name = ($file | path basename)
    let url = $"https://codeberg.org/api/v1/repos/($repo)/releases/tags/($tag)/assets?name=($name)"
    (^curl
        --fail
        --silent
        --show-error
        --header $"Authorization: token ($env.CODEBERG_TOKEN)"
        --header "Content-Type: application/octet-stream"
        --data-binary $"@($file)"
        --request POST
        $url)
}

def main [tag: string] {
    print $"Creating release ($tag)..."
    create-release $tag
    print $"(ansi green)OK: Release ($tag) ready(ansi reset)"

    for file in (glob woodpecker-settings-*) {
        print $"Uploading ($file)..."
        upload $file $tag
        print $"(ansi green)OK: Uploaded ($file)(ansi reset)"
    }
    print $"(ansi green)OK: Release upload complete(ansi reset)"
}

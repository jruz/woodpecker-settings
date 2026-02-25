#!/usr/bin/env nu

def create-release [tag: string]: nothing -> nothing {
    let headers = [Authorization $"token ($env.CODEBERG_TOKEN)"]
    let repo = $env.CI_REPO
    let url = $"https://codeberg.org/api/v1/repos/($repo)/releases"
    let body = { tag_name: $tag, name: $tag }
    (http post
        --headers $headers
        --content-type application/json
        $url
        $body)
}

def upload [file: path, tag: string]: nothing -> nothing {
    let headers = [Authorization $"token ($env.CODEBERG_TOKEN)"]
    let repo = $env.CI_REPO
    let name = ($file | path basename)
    let url = $"https://codeberg.org/api/v1/repos/($repo)/releases/tags/($tag)/assets?name=($name)"
    (open --raw $file
        | http post
            --headers $headers
            --content-type application/octet-stream
            $url)
}

def main [tag: string] {
    print $"Creating release ($tag)..."
    create-release $tag
    print $"(ansi green)OK: Release ($tag) created(ansi reset)"

    for file in (glob woodpecker-settings-*) {
        print $"Uploading ($file)..."
        upload $file $tag
        print $"(ansi green)OK: Uploaded ($file)(ansi reset)"
    }
    print $"(ansi green)OK: Release upload complete(ansi reset)"
}

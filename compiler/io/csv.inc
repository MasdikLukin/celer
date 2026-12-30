// Quotes double inside quoted fields. Preserve embedded newlines verbatim.
static char separator(const str& d){
    if(d.size()!=1||static_cast<unsigned char>(d[0])>=128||d[0]=='"'||d[0]=='\r'||d[0]=='\n')
        error("CSV delimiter must be a single ASCII character other than quote or newline");
    return d[0];
}
Rows csv_parse(const str& src,const str& delimiter){
    char sep=separator(delimiter);
    Rows rows;
    size_t i=src.compare(0,3,"\xef\xbb\xbf")==0?3:0;
    i64 width=0;
    while(i<src.size()){
        Strings row;
        if(width)row.reserve(width);
        for(;;){
            str field;
            if(i<src.size()&&src[i]=='"'){
                ++i;
                for(;;){
                    auto end=src.find('"',i);
                    if(end==str::npos)error("CSV: unterminated quoted field");
                    field.append(src,i,end-i);i=end+1;
                    if(i==src.size()||src[i]!='"')break;
                    field+='"';++i;
                }
            }else{
                auto begin=i;
                while(i<src.size()&&src[i]!=sep&&src[i]!='\r'&&src[i]!='\n'){
                    if(src[i]=='"')error("CSV: unexpected quote");
                    ++i;
                }
                field.assign(src,begin,i-begin);
            }
            row.append(std::move(field));
            if(i==src.size())break;
            char c=src[i++];
            if(c==sep)continue;
            if(c!='\r'&&c!='\n')error("CSV: unexpected character after quoted field");
            if(c=='\r'&&i<src.size()&&src[i]=='\n')++i;
            break;
        }
        width=std::min<i64>(row.size(),64);
        rows.append(std::move(row));
    }
    return rows;
}
str csv_stringify(const Rows& rows,const str& delimiter){
    char sep=separator(delimiter);
    str output;
    for(const auto& row:rows.data()){
        bool first=true;
        for(const auto& value:row.data()){
            if(!first)output+=sep;
            first=false;
            if(value.find(sep)==str::npos&&value.find_first_of("\"\r\n")==str::npos)output+=value;
            else{
                output+='"';
                for(char c:value){if(c=='"')output+='"';output+=c;}
                output+='"';
            }
            if(output.size()>text_limit)error("CSV exceeds Celer text limit");
        }
        output+='\n';
        if(output.size()>text_limit)error("CSV exceeds Celer text limit");
    }
    return output;
}
Rows csv_read(const str& path,const str& d){return csv_parse(fs_read(path),d);}
void csv_write(const str& path,const Rows& rows,const str& d){fs_write(path,csv_stringify(rows,d));}

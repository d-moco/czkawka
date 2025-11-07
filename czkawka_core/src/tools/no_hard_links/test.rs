use std::fs; use std::path::PathBuf; use tempfile::tempdir; use crate::tools::no_hard_links::NoHardLinks;

#[test]
fn test_no_hard_links() {
    // 创建临时目录
    let temp_dir = tempdir().unwrap();
    let temp_path = temp_dir.path();
    
    // 创建测试文件1（没有硬链接）
    let file1_path = temp_path.join("file1.txt");
    fs::write(&file1_path, "content1").unwrap();
    
    // 创建测试文件2
    let file2_path = temp_path.join("file2.txt");
    fs::write(&file2_path, "content2").unwrap();
    
    // 创建文件2的硬链接
    let hardlink_path = temp_path.join("file2_hardlink.txt");
    fs::hard_link(&file2_path, &hardlink_path).unwrap();
    
    // 创建子目录
    let sub_dir = temp_path.join("subdir");
    fs::create_dir(&sub_dir).unwrap();
    
    // 在子目录中创建测试文件3（没有硬链接）
    let file3_path = sub_dir.join("file3.txt");
    fs::write(&file3_path, "content3").unwrap();
    
    // 创建文件3的硬链接
    let hardlink3_path = sub_dir.join("file3_hardlink.txt");
    fs::hard_link(&file3_path, &hardlink3_path).unwrap();
    
    // 创建测试文件4（没有硬链接）
    let file4_path = sub_dir.join("file4.txt");
    fs::write(&file4_path, "content4").unwrap();
    
    // 初始化NoHardLinks工具
    let mut no_hard_links = NoHardLinks::new();
    
    // 设置要检查的目录
    no_hard_links.set_included_directory(vec![temp_path.to_path_buf()]);
    
    // 启用递归搜索
    no_hard_links.set_recursive_search(true);
    
    // 查找没有硬链接的文件
    no_hard_links.find_no_hard_links(None, None);
    
    // 检查结果
    let files = no_hard_links.get_files();
    
    // 应该只找到file1.txt和file4.txt
    assert_eq!(files.len(), 2);
    
    // 检查file1.txt是否在结果中
    assert!(files.iter().any(|f| f.path == file1_path));
    
    // 检查file4.txt是否在结果中
    assert!(files.iter().any(|f| f.path == file4_path));
    
    // 检查file2.txt和file3.txt不在结果中（它们有硬链接）
    assert!(!files.iter().any(|f| f.path == file2_path));
    assert!(!files.iter().any(|f| f.path == file3_path));
    
    println!("测试通过！");
}